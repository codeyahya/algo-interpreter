# Aserve

Aserve is an independent HTTP framework for Algo. The
`Aserve.algo` module defines its English HTTP API; this Rust crate supplies the HTTP runtime.
Applications import Aserve explicitly and do not need to contain Rust code.

## Install and run

From this repository, install the host with:

```powershell
cargo install --path aserve
aserve run path\to\server.algo
```

The host embeds and resolves `Aserve.algo`, so a standalone application needs no `algo.toml`,
Cargo project, or copied framework file. A project-local `Aserve.algo` takes precedence over the
bundled module. `cargo run --manifest-path aserve/Cargo.toml -- run aserve/examples/hello.algo`
is useful while developing the framework.

## Hello World

```algo
Algorithme Serveur
Importer "Aserve.algo"

Fonction Home(req: Request): Response
Debut
    Home = response(200, "Hello from Algo!")
FinFonction

Debut
    route("GET", "/", "Home")
    start_server(8080)
Fin
```

Run `aserve run server.algo`, then request `http://127.0.0.1:8080/`. `start_server(0)` asks
the operating system for an ephemeral port; the host prints the selected port, which is useful
for tests.

## Routes and request data

`route(method, path, handlerName)` registers GET, POST, PUT, PATCH, or DELETE routes. Paths
start with `/`; `{name}` marks a segment parameter. A path/method pair can be registered once.
`/users/{id}` matches `/users/42`, and `request_param(req, "id")` returns `"42"`. Requests expose
`method`, `path`, and UTF-8 `body` fields. Use `query_param(req, name)` and
`request_header(req, name)` for the first matching query or header value (empty string when
absent), and `has_request_param`, `has_query_param`, and `has_header` to distinguish missing
values from explicitly empty ones. Repeated query parameters and headers are preserved and can be
inspected with `query_param_count`, `query_param_at`, `header_count`, and `header_at`. Internal
fields on `Request`, `Response`, and `JsonValue` (`token`, `content_type`, `headers`, `raw`) are
implementation details due to Algo struct visibility rules and should not be accessed directly.

Static and dynamic routes are explicitly registered before `start_server`. A path with a known
route but unsupported method returns 405; an unknown path returns 404. Request bodies are limited
to 2 MiB and must be UTF-8.

## Responses and JSON

`response(status, body)` creates a text response. `empty_response(status)` creates an empty one.
`with_header(response, name, value)` returns a response with one additional header. `json(status,
value)` returns an `application/json` response.

`JsonValue` is an immutable wrapper around validated JSON text. Build values with `json_object`,
`json_array`, `json_set`, `json_append`, `json_string`, `json_integer`, `json_real`,
`json_boolean`, and `json_null`. Read values with `json_get`, `json_index`, `json_as_string`,
`json_as_integer`, `json_as_real`, and `json_as_boolean`; `json_text` serializes any value. A
missing property or out-of-range array index returns JSON null. Type conversions report a runtime
type diagnostic when the JSON value has the wrong kind.

```algo
Algorithme JsonApi
Importer "Aserve.algo"

Fonction Create(req: Request): Response
Variables
    incoming, outgoing: JsonValue
Debut
    incoming = parse_json(req.body)
    outgoing = json_set(json_object(), "received", incoming)
    Create = json(201, outgoing)
FinFonction

Debut
    route("POST", "/api/items", "Create")
    start_server(8080)
Fin
```

Malformed JSON raises a catchable runtime diagnostic. If it escapes the handler, Aserve returns
400 with a generic body and logs the diagnostic for the application developer. Other handler
runtime errors return 500, are logged locally, and do not stop the server. Do not return internal
diagnostic details to clients.

## Lifecycle and concurrency

Rust uses Axum and Tokio for concurrent network I/O. Requests cross a bounded channel and one
Algo handler runs at a time on the interpreter thread. The handler receives a temporary Request
value and must return a Response. Handler callbacks never run on Tokio worker threads. Ctrl+C
starts graceful server shutdown. `shutdown_server()` can also be called by a handler; after its
response is sent, Aserve stops accepting requests and closes the listener.

No async/await syntax is added to Algo. Aserve currently serializes Algo handler execution; long
or blocking handlers therefore delay other queued handlers. Handler errors are converted to safe
HTTP error responses while diagnostics stay on stderr.

## Limitations

- No middleware, WebSockets, TLS configuration, database layer, or dependency manager.
- No automatic route discovery; registration is explicit.
- Request headers/query/route parameters use string lookup functions rather than a general map.
- JSON values are immutable; `json_set` and `json_append` return new values.
- HTTP body size is capped at 2 MiB and body text must be UTF-8.
- One Algo handler executes at a time even while Tokio handles connections concurrently.
- Aserve applications use the `aserve` host; the regular `algo` CLI does not load extensions.

The complete examples are [hello.algo](examples/hello.algo) and
[json_api.algo](examples/json_api.algo). Integration tests launch actual Algo applications and
send HTTP requests over ephemeral ports.
