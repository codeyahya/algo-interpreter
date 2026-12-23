use algo::{
    Diagnostic, NativeContext, NativeRegistry,
    interpreter::{StructValue, Value},
    lexer::Span,
    types::{DeclaredType, SimpleType},
};
use axum::{
    Router,
    body::{Body, to_bytes},
    extract::State,
    http::{HeaderName, HeaderValue, Request, StatusCode},
    routing::any,
};
use serde_json::{Map, Value as Json};
use std::{cell::RefCell, collections::HashMap, rc::Rc, sync::Arc};
use tokio::sync::{mpsc, oneshot};

const JSON_ERROR_CODE: &str = "ASERVE-JSON-001";
const BODY_LIMIT: usize = 2 * 1024 * 1024;
pub const ASERVE_MODULE_NAME: &str = "Aserve.algo";
pub const ASERVE_MODULE: &str = include_str!("../lib/Aserve.algo");

/// Export a deterministic framework manifest directly from Aserve's live native registry.
pub fn manifest() -> Result<algo::NativeModuleManifest, String> {
    let registry = native_registry()?;
    Ok(registry.manifest(
        "aserve",
        Some(ASERVE_MODULE_NAME.to_string()),
        None,
        Some(ASERVE_MODULE.to_string()),
    ))
}

#[derive(Clone, Default)]
struct Shared(Rc<RefCell<ServerState>>);

#[derive(Default)]
struct ServerState {
    routes: Vec<Route>,
    requests: HashMap<i64, RequestData>,
    next_token: i64,
    started: bool,
    shutdown_requested: bool,
}

#[derive(Clone)]
struct Route {
    method: String,
    path: String,
    handler: String,
}

#[derive(Clone, Default)]
struct RequestData {
    params: HashMap<String, String>,
    query: Vec<(String, String)>,
    headers: Vec<(String, String)>,
}

struct RequestEvent {
    method: String,
    path: String,
    body: String,
    data: RequestData,
    response: oneshot::Sender<WireResponse>,
}

enum Event {
    Request(RequestEvent),
    Stop,
}

struct WireResponse {
    status: u16,
    body: String,
    content_type: Option<String>,
    headers: HashMap<String, String>,
}

/// Build the host functions used by the separately imported `Aserve.algo` module.
pub fn native_registry() -> Result<NativeRegistry, String> {
    let state = Shared::default();
    let mut registry = NativeRegistry::new();

    register(
        &mut registry,
        "_aserve_route",
        vec![string(), string(), string()],
        None,
        {
            let state = state.clone();
            move |_context, args, span| {
                let method = string_arg(args, 0, span)?.to_ascii_uppercase();
                let path = string_arg(args, 1, span)?.to_owned();
                let handler = string_arg(args, 2, span)?.to_owned();
                if !matches!(method.as_str(), "GET" | "POST" | "PUT" | "PATCH" | "DELETE") {
                    return Err(Diagnostic::runtime(
                        format!("Unsupported Aserve HTTP method '{method}'"),
                        span,
                    ));
                }
                validate_route_path(&path, span)?;
                let mut state = state.0.borrow_mut();
                if state.started {
                    return Err(Diagnostic::runtime(
                        "Cannot register Aserve routes after server startup",
                        span,
                    ));
                }
                if state.routes.iter().any(|route| {
                    route.method == method && route_identity(&route.path) == route_identity(&path)
                }) {
                    return Err(Diagnostic::runtime(
                        format!("Duplicate Aserve route {method} {path}"),
                        span,
                    ));
                }
                state.routes.push(Route {
                    method,
                    path,
                    handler,
                });
                Ok(Value::Integer(0))
            }
        },
    )?;
    register(
        &mut registry,
        "_aserve_start_server",
        vec![integer()],
        None,
        {
            let state = state.clone();
            move |context, args, span| {
                let port = integer_arg(args, 0, span)?;
                if !(0..=65535).contains(&port) {
                    return Err(Diagnostic::runtime(
                        "Aserve port must be between 0 and 65535",
                        span,
                    ));
                }
                start_server(context, state.clone(), port as u16, span)?;
                Ok(Value::Integer(0))
            }
        },
    )?;
    register(&mut registry, "_aserve_shutdown_server", vec![], None, {
        let state = state.clone();
        move |_context, _args, _span| {
            state.0.borrow_mut().shutdown_requested = true;
            Ok(Value::Integer(0))
        }
    })?;
    register(
        &mut registry,
        "_aserve_response",
        vec![integer(), string()],
        Some(struct_type("Response")),
        |_context, args, span| {
            response_value(
                integer_arg(args, 0, span)?,
                string_arg(args, 1, span)?,
                "text/plain; charset=utf-8",
                HashMap::new(),
                span,
            )
        },
    )?;
    register(
        &mut registry,
        "_aserve_empty_response",
        vec![integer()],
        Some(struct_type("Response")),
        |_context, args, span| {
            response_value(
                integer_arg(args, 0, span)?,
                String::new(),
                "",
                HashMap::new(),
                span,
            )
        },
    )?;
    register(
        &mut registry,
        "_aserve_with_header",
        vec![struct_type("Response"), string(), string()],
        Some(struct_type("Response")),
        |_context, args, span| {
            let mut response = struct_arg(args, 0, "Response", span)?;
            let key = string_arg(args, 1, span)?.to_owned();
            let value = string_arg(args, 2, span)?.to_owned();
            validate_header(&key, &value, span)?;
            if key.eq_ignore_ascii_case("content-type") {
                response
                    .fields
                    .insert("content_type".into(), Value::String(value));
                return Ok(Value::Struct(response));
            }
            let mut headers: HashMap<String, String> =
                serde_json::from_str(field_string(&response, "headers", span)?)
                    .map_err(|_| Diagnostic::runtime("Malformed Response headers", span))?;
            headers.insert(key, value);
            response.fields.insert(
                "headers".into(),
                Value::String(serde_json::to_string(&headers).unwrap_or_else(|_| "{}".into())),
            );
            Ok(Value::Struct(response))
        },
    )?;
    register(
        &mut registry,
        "_aserve_json",
        vec![integer(), struct_type("JsonValue")],
        Some(struct_type("Response")),
        |_context, args, span| {
            let value = json_arg(args, 1, span)?;
            response_value(
                integer_arg(args, 0, span)?,
                serde_json::to_string(&value).map_err(|error| {
                    Diagnostic::runtime(format!("Could not serialize JSON response: {error}"), span)
                })?,
                "application/json; charset=utf-8",
                HashMap::new(),
                span,
            )
        },
    )?;
    register_request_lookups(&mut registry, &state)?;

    register_json_functions(&mut registry)?;
    Ok(registry)
}

fn register<F>(
    registry: &mut NativeRegistry,
    name: &str,
    parameters: Vec<DeclaredType>,
    return_type: Option<DeclaredType>,
    function: F,
) -> Result<(), String>
where
    F: for<'a> Fn(&mut NativeContext<'a>, &[Value], Span) -> Result<Value, Diagnostic> + 'static,
{
    registry.register_typed(name, parameters, return_type, function)
}

fn register_request_lookups(registry: &mut NativeRegistry, state: &Shared) -> Result<(), String> {
    register_request_lookup(registry, state, "_aserve_request_param", Lookup::Param)?;
    register_request_lookup(registry, state, "_aserve_query_param", Lookup::Query)?;
    register_request_lookup(registry, state, "_aserve_request_header", Lookup::Header)?;
    register_request_has(registry, state, "_aserve_has_request_param", Lookup::Param)?;
    register_request_has(registry, state, "_aserve_has_query_param", Lookup::Query)?;
    register_request_has(registry, state, "_aserve_has_header", Lookup::Header)?;
    register_request_count(registry, state, "_aserve_query_param_count", Lookup::Query)?;
    register_request_count(registry, state, "_aserve_header_count", Lookup::Header)?;
    register_request_at(registry, state, "_aserve_query_param_at", Lookup::Query)?;
    register_request_at(registry, state, "_aserve_header_at", Lookup::Header)?;
    Ok(())
}

fn find_lookup_values<'a>(data: &'a RequestData, lookup: Lookup, key: &str) -> Vec<&'a str> {
    match lookup {
        Lookup::Param => data.params.get(key).map(String::as_str).into_iter().collect(),
        Lookup::Query => data
            .query
            .iter()
            .filter_map(|(k, v)| (k == key).then_some(v.as_str()))
            .collect(),
        Lookup::Header => {
            let lower = key.to_ascii_lowercase();
            data.headers
                .iter()
                .filter_map(|(k, v)| (k == &lower).then_some(v.as_str()))
                .collect()
        }
    }
}

fn active_request_data<'a>(
    state: &'a ServerState,
    args: &[Value],
    span: Span,
) -> Result<(&'a RequestData, String), Diagnostic> {
    let request = struct_arg(args, 0, "Request", span)?;
    let token = field_integer(&request, "token", span)?;
    let key = string_arg(args, 1, span)?;
    let data = state
        .requests
        .get(&token)
        .ok_or_else(|| Diagnostic::runtime("Aserve request is no longer active", span))?;
    Ok((data, key))
}

fn register_request_lookup(
    registry: &mut NativeRegistry,
    state: &Shared,
    name: &str,
    lookup: Lookup,
) -> Result<(), String> {
    let state = state.clone();
    register(
        registry,
        name,
        vec![struct_type("Request"), string()],
        Some(string()),
        move |_context, args, span| {
            let state = state.0.borrow();
            let (data, key) = active_request_data(&state, args, span)?;
            let value = find_lookup_values(data, lookup, &key)
                .into_iter()
                .next()
                .unwrap_or_default()
                .to_owned();
            Ok(Value::String(value))
        },
    )
}

fn register_request_has(
    registry: &mut NativeRegistry,
    state: &Shared,
    name: &str,
    lookup: Lookup,
) -> Result<(), String> {
    let state = state.clone();
    register(
        registry,
        name,
        vec![struct_type("Request"), string()],
        Some(boolean()),
        move |_context, args, span| {
            let state = state.0.borrow();
            let (data, key) = active_request_data(&state, args, span)?;
            let present = !find_lookup_values(data, lookup, &key).is_empty();
            Ok(Value::Boolean(present))
        },
    )
}

fn register_request_count(
    registry: &mut NativeRegistry,
    state: &Shared,
    name: &str,
    lookup: Lookup,
) -> Result<(), String> {
    let state = state.clone();
    register(
        registry,
        name,
        vec![struct_type("Request"), string()],
        Some(integer()),
        move |_context, args, span| {
            let state = state.0.borrow();
            let (data, key) = active_request_data(&state, args, span)?;
            let count = find_lookup_values(data, lookup, &key).len() as i64;
            Ok(Value::Integer(count))
        },
    )
}

fn register_request_at(
    registry: &mut NativeRegistry,
    state: &Shared,
    name: &str,
    lookup: Lookup,
) -> Result<(), String> {
    let state = state.clone();
    register(
        registry,
        name,
        vec![struct_type("Request"), string(), integer()],
        Some(string()),
        move |_context, args, span| {
            let index = integer_arg(args, 2, span)?;
            let index = usize::try_from(index)
                .map_err(|_| Diagnostic::runtime("Lookup index must be non-negative", span))?;
            let state = state.0.borrow();
            let (data, key) = active_request_data(&state, args, span)?;
            let value = find_lookup_values(data, lookup, &key)
                .get(index)
                .copied()
                .unwrap_or_default()
                .to_owned();
            Ok(Value::String(value))
        },
    )
}

#[derive(Clone, Copy)]
enum Lookup {
    Param,
    Query,
    Header,
}

fn register_json_functions(registry: &mut NativeRegistry) -> Result<(), String> {
    let json_type = struct_type("JsonValue");
    register(
        registry,
        "_aserve_parse_json",
        vec![string()],
        Some(json_type.clone()),
        |_context, args, span| {
            let text = string_arg(args, 0, span)?;
            let value: Json = serde_json::from_str(&text).map_err(|error| {
                Diagnostic::runtime(format!("Invalid JSON request body: {error}"), span)
                    .with_code(JSON_ERROR_CODE)
            })?;
            json_wrapper(value, span)
        },
    )?;
    register(
        registry,
        "_aserve_json_null",
        vec![],
        Some(json_type.clone()),
        |_context, _args, span| json_wrapper(Json::Null, span),
    )?;
    register(
        registry,
        "_aserve_json_string",
        vec![string()],
        Some(json_type.clone()),
        |_context, args, span| {
            json_wrapper(Json::String(string_arg(args, 0, span)?.to_owned()), span)
        },
    )?;
    register(
        registry,
        "_aserve_json_integer",
        vec![integer()],
        Some(json_type.clone()),
        |_context, args, span| json_wrapper(Json::from(integer_arg(args, 0, span)?), span),
    )?;
    register(
        registry,
        "_aserve_json_real",
        vec![real()],
        Some(json_type.clone()),
        |_context, args, span| {
            let value = real_arg(args, 0, span)?;
            serde_json::Number::from_f64(value)
                .map(|value| json_wrapper(Json::Number(value), span))
                .unwrap_or_else(|| Err(Diagnostic::runtime("JSON numbers must be finite", span)))
        },
    )?;
    register(
        registry,
        "_aserve_json_boolean",
        vec![boolean()],
        Some(json_type.clone()),
        |_context, args, span| match args.first() {
            Some(Value::Boolean(value)) => json_wrapper(Json::Bool(*value), span),
            _ => Err(arg_error("booleen", span)),
        },
    )?;
    register(
        registry,
        "_aserve_json_object",
        vec![],
        Some(json_type.clone()),
        |_context, _args, span| json_wrapper(Json::Object(Map::new()), span),
    )?;
    register(
        registry,
        "_aserve_json_array",
        vec![],
        Some(json_type.clone()),
        |_context, _args, span| json_wrapper(Json::Array(Vec::new()), span),
    )?;
    register(
        registry,
        "_aserve_json_set",
        vec![json_type.clone(), string(), json_type.clone()],
        Some(json_type.clone()),
        |_context, args, span| {
            let mut value = json_arg(args, 0, span)?;
            let Json::Object(object) = &mut value else {
                return Err(Diagnostic::runtime("json_set requires a JSON object", span));
            };
            object.insert(
                string_arg(args, 1, span)?.to_owned(),
                json_arg(args, 2, span)?,
            );
            json_wrapper(value, span)
        },
    )?;
    register(
        registry,
        "_aserve_json_append",
        vec![json_type.clone(), json_type.clone()],
        Some(json_type.clone()),
        |_context, args, span| {
            let mut value = json_arg(args, 0, span)?;
            let Json::Array(array) = &mut value else {
                return Err(Diagnostic::runtime(
                    "json_append requires a JSON array",
                    span,
                ));
            };
            array.push(json_arg(args, 1, span)?);
            json_wrapper(value, span)
        },
    )?;
    register(
        registry,
        "_aserve_json_get",
        vec![json_type.clone(), string()],
        Some(json_type.clone()),
        |_context, args, span| {
            let value = json_arg(args, 0, span)?;
            let key = string_arg(args, 1, span)?;
            let found = value.get(&key).cloned().unwrap_or(Json::Null);
            json_wrapper(found, span)
        },
    )?;
    register(
        registry,
        "_aserve_json_index",
        vec![json_type.clone(), integer()],
        Some(json_type.clone()),
        |_context, args, span| {
            let value = json_arg(args, 0, span)?;
            let index = usize::try_from(integer_arg(args, 1, span)?)
                .map_err(|_| Diagnostic::runtime("JSON array index must be non-negative", span))?;
            let found = value.get(index).cloned().unwrap_or(Json::Null);
            json_wrapper(found, span)
        },
    )?;
    register(
        registry,
        "_aserve_json_text",
        vec![json_type.clone()],
        Some(string()),
        |_context, args, span| {
            Ok(Value::String(
                serde_json::to_string(&json_arg(args, 0, span)?)
                    .map_err(|error| Diagnostic::runtime(error.to_string(), span))?,
            ))
        },
    )?;
    register(
        registry,
        "_aserve_json_as_string",
        vec![json_type.clone()],
        Some(string()),
        |_context, args, span| {
            json_arg(args, 0, span)?
                .as_str()
                .map(|text| Value::String(text.into()))
                .ok_or_else(|| Diagnostic::type_error("JSON value is not a string", span))
        },
    )?;
    register(
        registry,
        "_aserve_json_as_integer",
        vec![json_type.clone()],
        Some(integer()),
        |_context, args, span| {
            json_arg(args, 0, span)?
                .as_i64()
                .map(Value::Integer)
                .ok_or_else(|| Diagnostic::type_error("JSON value is not an entier", span))
        },
    )?;
    register(
        registry,
        "_aserve_json_as_real",
        vec![json_type.clone()],
        Some(real()),
        |_context, args, span| {
            json_arg(args, 0, span)?
                .as_f64()
                .map(Value::Real)
                .ok_or_else(|| Diagnostic::type_error("JSON value is not a number", span))
        },
    )?;
    register(
        registry,
        "_aserve_json_as_boolean",
        vec![json_type],
        Some(boolean()),
        |_context, args, span| {
            json_arg(args, 0, span)?
                .as_bool()
                .map(Value::Boolean)
                .ok_or_else(|| Diagnostic::type_error("JSON value is not a booleen", span))
        },
    )?;
    Ok(())
}

struct LifecycleGuard(Shared);

impl Drop for LifecycleGuard {
    fn drop(&mut self) {
        let mut state = self.0.0.borrow_mut();
        state.started = false;
        state.shutdown_requested = false;
    }
}

fn start_server(
    context: &mut NativeContext<'_>,
    shared: Shared,
    port: u16,
    span: Span,
) -> Result<(), Diagnostic> {
    {
        let state = shared.0.borrow();
        if state.started {
            return Err(Diagnostic::runtime(
                "Aserve server is already running",
                span,
            ));
        }
    }
    let routes = shared.0.borrow().routes.clone();
    let request_type = struct_type("Request");
    let response_type = struct_type("Response");
    for route in &routes {
        context
            .validate_callback(
                &route.handler,
                std::slice::from_ref(&request_type),
                Some(&response_type),
                span,
            )
            .map_err(|mut error| {
                error.message = format!(
                    "Invalid handler for route {} {}: {}",
                    route.method, route.path, error.message
                );
                error
            })?;
    }
    shared.0.borrow_mut().started = true;
    let _guard = LifecycleGuard(shared.clone());
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|error| {
            Diagnostic::runtime(format!("Could not initialize Aserve: {error}"), span)
        })?;
    let listener = runtime
        .block_on(tokio::net::TcpListener::bind(("0.0.0.0", port)))
        .map_err(|error| {
            Diagnostic::runtime(format!("Could not bind Aserve server: {error}"), span)
        })?;
    let address = listener.local_addr().map_err(|error| {
        Diagnostic::runtime(format!("Could not inspect Aserve listener: {error}"), span)
    })?;
    let (events_tx, mut events_rx) = mpsc::channel::<Event>(64);
    let app = Router::new()
        .fallback(any(receive_request))
        .with_state(events_tx.clone());
    let (stop_tx, stop_rx) = oneshot::channel::<()>();
    let server_events = events_tx.clone();
    let server = runtime.spawn(async move {
        let result = axum::serve(listener, app)
            .with_graceful_shutdown(async {
                let _ = stop_rx.await;
            })
            .await;
        let _ = server_events.send(Event::Stop).await;
        result
    });
    let signal_events = events_tx.clone();
    let signal_task = runtime.spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            let _ = signal_events.send(Event::Stop).await;
        }
    });
    println!("Aserve listening on http://127.0.0.1:{}", address.port());
    let routes = Arc::new(routes);
    let result = context.run_application(
        |_context| Ok(()),
        |context| {
            if shared.0.borrow().shutdown_requested {
                return Ok(false);
            }
            match events_rx.blocking_recv() {
                Some(Event::Stop) | None => Ok(false),
                Some(Event::Request(event)) => {
                    let route_match = match_route(&routes, &event.method, &event.path);
                    let response = match route_match {
                        RouteMatch::NotFound => wire_error(404, "Not Found"),
                        RouteMatch::MethodNotAllowed => wire_error(405, "Method Not Allowed"),
                        RouteMatch::Found(route, params) => {
                            let token = {
                                let mut state = shared.0.borrow_mut();
                                state.next_token = state.next_token.wrapping_add(1).max(1);
                                let token = state.next_token;
                                let mut data = event.data;
                                data.params = params;
                                state.requests.insert(token, data);
                                token
                            };
                            let request =
                                request_value(&event.method, &event.path, &event.body, token);
                            let handler = context.invoke_callback(&route.handler, &[request], span);
                            shared.0.borrow_mut().requests.remove(&token);
                            match handler {
                                Ok(value) => match parse_response(value, span) {
                                    Ok(response) => response,
                                    Err(error) => {
                                        eprintln!("Aserve handler response error: {error}");
                                        wire_error(500, "Internal Server Error")
                                    }
                                },
                                Err(error) => {
                                    eprintln!(
                                        "Aserve handler '{}' failed: {}",
                                        route.handler, error.message
                                    );
                                    if error.code == Some(JSON_ERROR_CODE) {
                                        wire_error(400, "Invalid JSON")
                                    } else {
                                        wire_error(500, "Internal Server Error")
                                    }
                                }
                            }
                        }
                    };
                    let _ = event.response.send(response);
                    Ok(!shared.0.borrow().shutdown_requested)
                }
            }
        },
        |_context| {
            let _ = stop_tx.send(());
            Ok(())
        },
    );
    signal_task.abort();
    let server_result = runtime
        .block_on(server)
        .map_err(|error| Diagnostic::runtime(format!("Aserve server task failed: {error}"), span))?
        .map_err(|error| {
            Diagnostic::runtime(format!("Aserve server stopped unexpectedly: {error}"), span)
        });
    result?;
    server_result
}

async fn receive_request(
    State(sender): State<mpsc::Sender<Event>>,
    request: Request<Body>,
) -> axum::response::Response {
    let method = request.method().as_str().to_owned();
    let path = request.uri().path().to_owned();
    let query = url::form_urlencoded::parse(request.uri().query().unwrap_or("").as_bytes())
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
        .collect();
    let headers = request
        .headers()
        .iter()
        .filter_map(|(name, value)| {
            value
                .to_str()
                .ok()
                .map(|value| (name.as_str().to_ascii_lowercase(), value.to_owned()))
        })
        .collect();
    let body = match to_bytes(request.into_body(), BODY_LIMIT).await {
        Ok(body) => match String::from_utf8(body.to_vec()) {
            Ok(body) => body,
            Err(_) => return http_response(wire_error(400, "Request body must be UTF-8")),
        },
        Err(_) => return http_response(wire_error(413, "Request body too large")),
    };
    let (response_tx, response_rx) = oneshot::channel();
    let event = RequestEvent {
        method,
        path,
        body,
        data: RequestData {
            query,
            headers,
            params: HashMap::new(),
        },
        response: response_tx,
    };
    if sender.send(Event::Request(event)).await.is_err() {
        return http_response(wire_error(503, "Server is shutting down"));
    }
    match response_rx.await {
        Ok(response) => http_response(response),
        Err(_) => http_response(wire_error(503, "Server is shutting down")),
    }
}

fn match_route(routes: &[Route], method: &str, path: &str) -> RouteMatch {
    let path_matches: Vec<_> = routes
        .iter()
        .filter_map(|route| match_path(&route.path, path).map(|params| (route, params)))
        .collect();
    if let Some((route, params)) = path_matches
        .iter()
        .find(|(route, _)| route.method.eq_ignore_ascii_case(method))
    {
        RouteMatch::Found((*route).clone(), params.clone())
    } else if path_matches.is_empty() {
        RouteMatch::NotFound
    } else {
        RouteMatch::MethodNotAllowed
    }
}

enum RouteMatch {
    Found(Route, HashMap<String, String>),
    NotFound,
    MethodNotAllowed,
}

fn match_path(pattern: &str, path: &str) -> Option<HashMap<String, String>> {
    let expected = path_segments(pattern)?;
    let actual = path_segments(path)?;
    if expected.len() != actual.len() {
        return None;
    }
    let mut params = HashMap::new();
    for (expected, actual) in expected.iter().zip(actual.iter()) {
        let decoded = percent_encoding::percent_decode_str(actual)
            .decode_utf8()
            .ok()?;
        if expected.starts_with('{') && expected.ends_with('}') {
            params.insert(
                expected[1..expected.len() - 1].to_owned(),
                decoded.into_owned(),
            );
        } else if *expected != decoded.as_ref() {
            return None;
        }
    }
    Some(params)
}

fn path_segments(path: &str) -> Option<Vec<&str>> {
    let path = path.strip_prefix('/')?;
    let path = path.strip_suffix('/').unwrap_or(path);
    if path.is_empty() {
        return Some(Vec::new());
    }
    let segments: Vec<_> = path.split('/').collect();
    (!segments.iter().any(|segment| segment.is_empty())).then_some(segments)
}

fn route_identity(path: &str) -> String {
    path_segments(path)
        .unwrap_or_default()
        .into_iter()
        .map(|segment| {
            if segment.starts_with('{') && segment.ends_with('}') {
                "{}"
            } else {
                segment
            }
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn validate_route_path(path: &str, span: Span) -> Result<(), Diagnostic> {
    if !path.starts_with('/') || path.contains('?') || path.contains('#') || path.contains("//") {
        return Err(Diagnostic::runtime(
            "Aserve route path must be an absolute path without query or fragment",
            span,
        ));
    }
    let mut parameter_names = std::collections::HashSet::new();
    for segment in path.split('/').skip(1) {
        let opens = segment.starts_with('{');
        let closes = segment.ends_with('}');
        if opens != closes
            || opens && (segment.len() < 3 || segment[1..segment.len() - 1].contains(['{', '}']))
        {
            return Err(Diagnostic::runtime(
                format!("Invalid dynamic route segment '{segment}'"),
                span,
            ));
        }
        if opens
            && !segment[1..segment.len() - 1]
                .chars()
                .all(|ch| ch.is_alphanumeric() || ch == '_')
        {
            return Err(Diagnostic::runtime(
                format!("Invalid route parameter name in '{segment}'"),
                span,
            ));
        }
        if opens && !parameter_names.insert(&segment[1..segment.len() - 1]) {
            return Err(Diagnostic::runtime(
                format!("Duplicate route parameter in '{path}'"),
                span,
            ));
        }
    }
    Ok(())
}

fn request_value(method: &str, path: &str, body: &str, token: i64) -> Value {
    Value::Struct(StructValue {
        type_name: "Request".into(),
        fields: HashMap::from([
            ("method".into(), Value::String(method.into())),
            ("path".into(), Value::String(path.into())),
            ("body".into(), Value::String(body.into())),
            ("token".into(), Value::Integer(token)),
        ]),
    })
}

fn response_value(
    status: i64,
    body: String,
    content_type: &str,
    headers: HashMap<String, String>,
    span: Span,
) -> Result<Value, Diagnostic> {
    validate_status(status, span)?;
    Ok(Value::Struct(StructValue {
        type_name: "Response".into(),
        fields: HashMap::from([
            ("status".into(), Value::Integer(status)),
            ("body".into(), Value::String(body)),
            ("content_type".into(), Value::String(content_type.into())),
            (
                "headers".into(),
                Value::String(serde_json::to_string(&headers).unwrap_or_else(|_| "{}".into())),
            ),
        ]),
    }))
}

fn parse_response(value: Value, span: Span) -> Result<WireResponse, Diagnostic> {
    let Value::Struct(value) = value else {
        return Err(Diagnostic::type_error(
            "Aserve handler must return Response",
            span,
        ));
    };
    if !value.type_name.eq_ignore_ascii_case("Response") {
        return Err(Diagnostic::type_error(
            "Aserve handler must return Response",
            span,
        ));
    }
    let status = field_integer(&value, "status", span)?;
    validate_status(status, span)?;
    let headers: HashMap<String, String> =
        serde_json::from_str(field_string(&value, "headers", span)?)
            .map_err(|_| Diagnostic::runtime("Malformed Response headers", span))?;
    for (name, value) in &headers {
        validate_header(name, value, span)?;
    }
    let content_type = field_string(&value, "content_type", span)?.to_owned();
    if !content_type.is_empty() {
        HeaderValue::from_str(&content_type)
            .map_err(|_| Diagnostic::runtime("Invalid response content type", span))?;
    }
    Ok(WireResponse {
        status: status as u16,
        body: field_string(&value, "body", span)?.to_owned(),
        content_type: (!content_type.is_empty()).then_some(content_type),
        headers,
    })
}

fn http_response(response: WireResponse) -> axum::response::Response {
    let mut builder = axum::http::Response::builder()
        .status(StatusCode::from_u16(response.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR));
    if let Some(content_type) = response.content_type {
        builder = builder.header(axum::http::header::CONTENT_TYPE, content_type);
    }
    for (name, value) in response.headers {
        if let (Ok(name), Ok(value)) = (
            HeaderName::from_bytes(name.as_bytes()),
            HeaderValue::from_str(&value),
        ) {
            builder = builder.header(name, value);
        }
    }
    builder
        .body(Body::from(response.body))
        .unwrap_or_else(|_| axum::http::Response::new(Body::from("Internal Server Error")))
}

fn wire_error(status: u16, body: &str) -> WireResponse {
    WireResponse {
        status,
        body: body.into(),
        content_type: Some("text/plain; charset=utf-8".into()),
        headers: HashMap::new(),
    }
}

fn validate_header(name: &str, value: &str, span: Span) -> Result<(), Diagnostic> {
    HeaderName::from_bytes(name.as_bytes())
        .map_err(|_| Diagnostic::runtime("Invalid HTTP response header name", span))?;
    HeaderValue::from_str(value)
        .map_err(|_| Diagnostic::runtime("Invalid HTTP response header value", span))?;
    Ok(())
}

fn validate_status(status: i64, span: Span) -> Result<(), Diagnostic> {
    if (100..=599).contains(&status) {
        Ok(())
    } else {
        Err(Diagnostic::runtime(
            "HTTP response status must be between 100 and 599",
            span,
        ))
    }
}

fn json_wrapper(value: Json, span: Span) -> Result<Value, Diagnostic> {
    let raw = serde_json::to_string(&value)
        .map_err(|error| Diagnostic::runtime(format!("Could not encode JSON: {error}"), span))?;
    Ok(Value::Struct(StructValue {
        type_name: "JsonValue".into(),
        fields: HashMap::from([("raw".into(), Value::String(raw))]),
    }))
}

fn json_arg(args: &[Value], index: usize, span: Span) -> Result<Json, Diagnostic> {
    let value = struct_arg(args, index, "JsonValue", span)?;
    serde_json::from_str(field_string(&value, "raw", span)?)
        .map_err(|error| Diagnostic::runtime(format!("Invalid internal JsonValue: {error}"), span))
}

fn struct_arg(
    args: &[Value],
    index: usize,
    expected: &str,
    span: Span,
) -> Result<StructValue, Diagnostic> {
    match args.get(index) {
        Some(Value::Struct(value)) if value.type_name.eq_ignore_ascii_case(expected) => {
            Ok(value.clone())
        }
        _ => Err(Diagnostic::type_error(format!("Expected {expected}"), span)),
    }
}

fn string_arg(args: &[Value], index: usize, span: Span) -> Result<String, Diagnostic> {
    match args.get(index) {
        Some(Value::String(value)) => Ok(value.clone()),
        Some(Value::Character(value)) => Ok(value.to_string()),
        _ => Err(arg_error("chaine", span)),
    }
}

fn integer_arg(args: &[Value], index: usize, span: Span) -> Result<i64, Diagnostic> {
    match args.get(index) {
        Some(Value::Integer(value)) => Ok(*value),
        _ => Err(arg_error("entier", span)),
    }
}

fn real_arg(args: &[Value], index: usize, span: Span) -> Result<f64, Diagnostic> {
    match args.get(index) {
        Some(Value::Real(value)) => Ok(*value),
        Some(Value::Integer(value)) => Ok(*value as f64),
        _ => Err(arg_error("reel", span)),
    }
}

fn field_integer(value: &StructValue, field: &str, span: Span) -> Result<i64, Diagnostic> {
    match value.fields.get(field) {
        Some(Value::Integer(value)) => Ok(*value),
        _ => Err(Diagnostic::runtime(
            format!("Malformed Aserve value field '{field}'"),
            span,
        )),
    }
}

fn field_string<'a>(
    value: &'a StructValue,
    field: &str,
    span: Span,
) -> Result<&'a str, Diagnostic> {
    match value.fields.get(field) {
        Some(Value::String(value)) => Ok(value),
        _ => Err(Diagnostic::runtime(
            format!("Malformed Aserve value field '{field}'"),
            span,
        )),
    }
}

fn arg_error(expected: &str, span: Span) -> Diagnostic {
    Diagnostic::type_error(format!("Aserve native argument expects {expected}"), span)
}
fn string() -> DeclaredType {
    DeclaredType::Simple(SimpleType::String)
}
fn integer() -> DeclaredType {
    DeclaredType::Simple(SimpleType::Integer)
}
fn real() -> DeclaredType {
    DeclaredType::Simple(SimpleType::Real)
}
fn boolean() -> DeclaredType {
    DeclaredType::Simple(SimpleType::Boolean)
}
fn struct_type(name: &str) -> DeclaredType {
    DeclaredType::Struct(name.into())
}
