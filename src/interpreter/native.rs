//! Synchronous, interpreter-thread-confined native function registration.

use super::{IOHandler, Value};
use crate::{
    diagnostics::Diagnostic,
    lexer::Span,
    types::{ArrayElementType, ArrayType, DeclaredType, SimpleType},
};
use serde_json::{Value as JsonValue, json};
use std::{collections::HashMap, path::Path, rc::Rc};

pub const MANIFEST_SCHEMA_VERSION: u32 = 1;

type NativeFn = dyn for<'a> Fn(&mut NativeContext<'a>, &[Value], Span) -> Result<Value, Diagnostic>;

/// Registered Rust functions callable from Algo. The registry deliberately uses `Rc` and is
/// neither `Send` nor `Sync`: native code must marshal external events to the interpreter thread.
#[derive(Clone, Default)]
pub struct NativeRegistry {
    functions: HashMap<String, Rc<NativeFn>>,
    signatures: HashMap<String, NativeSignature>,
    docs: HashMap<String, NativeMetadata>,
}

/// Optional documentation and parameter names attached to a registered native function.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NativeMetadata {
    pub parameter_names: Vec<String>,
    pub doc: Option<String>,
}

/// Versioned, host-agnostic manifest describing a framework's native API and optional Algo module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeModuleManifest {
    pub schema_version: u32,
    pub framework: String,
    pub module: Option<String>,
    pub module_path: Option<String>,
    pub module_source: Option<String>,
    pub natives: Vec<NativeManifestEntry>,
}

/// A single native procedure or function entry inside a `NativeModuleManifest`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeManifestEntry {
    pub signature: NativeSignature,
    pub parameter_names: Vec<String>,
    pub doc: Option<String>,
}

impl NativeManifestEntry {
    pub fn display_signature(&self) -> String {
        let params: Vec<String> = self
            .signature
            .parameters
            .iter()
            .enumerate()
            .map(|(index, ty)| {
                let ty_text = format_declared_type(ty);
                match self.parameter_names.get(index) {
                    Some(name) if !name.trim().is_empty() => format!("{name}: {ty_text}"),
                    _ => ty_text,
                }
            })
            .collect();
        match &self.signature.return_type {
            Some(ret) => format!(
                "Fonction {}({}): {}",
                self.signature.name,
                params.join(", "),
                format_declared_type(ret)
            ),
            None => format!("Procedure {}({})", self.signature.name, params.join(", ")),
        }
    }

    pub fn parameter_labels(&self) -> Vec<String> {
        self.signature
            .parameters
            .iter()
            .enumerate()
            .map(|(index, ty)| {
                let ty_text = format_declared_type(ty);
                match self.parameter_names.get(index) {
                    Some(name) if !name.trim().is_empty() => format!("{name}: {ty_text}"),
                    _ => ty_text,
                }
            })
            .collect()
    }
}

impl NativeModuleManifest {
    pub fn signatures(&self) -> Vec<NativeSignature> {
        self.natives
            .iter()
            .map(|entry| entry.signature.clone())
            .collect()
    }

    /// Serialize this manifest deterministically as pretty-printed JSON.
    pub fn to_json_pretty(&self) -> Result<String, String> {
        let mut natives = self.natives.clone();
        natives.sort_by(|a, b| {
            a.signature
                .name
                .to_ascii_lowercase()
                .cmp(&b.signature.name.to_ascii_lowercase())
                .then_with(|| a.signature.name.cmp(&b.signature.name))
        });

        let mut root = serde_json::Map::new();
        root.insert("schemaVersion".into(), json!(self.schema_version));
        root.insert("framework".into(), json!(self.framework));
        if let Some(module) = &self.module {
            root.insert("module".into(), json!(module));
        }
        if let Some(module_path) = &self.module_path {
            root.insert("modulePath".into(), json!(module_path));
        }
        if let Some(module_source) = &self.module_source {
            root.insert("moduleSource".into(), json!(module_source));
        }
        let native_values: Vec<JsonValue> = natives
            .into_iter()
            .map(|entry| {
                let parameters: Vec<JsonValue> = entry
                    .signature
                    .parameters
                    .iter()
                    .enumerate()
                    .map(|(index, ty)| {
                        let mut param = serde_json::Map::new();
                        if let Some(name) = entry
                            .parameter_names
                            .get(index)
                            .filter(|n| !n.trim().is_empty())
                        {
                            param.insert("name".into(), json!(name));
                        }
                        param.insert("type".into(), declared_type_to_json(ty));
                        JsonValue::Object(param)
                    })
                    .collect();
                let mut obj = serde_json::Map::new();
                obj.insert("name".into(), json!(entry.signature.name));
                obj.insert("parameters".into(), JsonValue::Array(parameters));
                obj.insert(
                    "returnType".into(),
                    match &entry.signature.return_type {
                        Some(ty) => declared_type_to_json(ty),
                        None => JsonValue::Null,
                    },
                );
                if let Some(doc) = entry.doc.as_deref().filter(|d| !d.trim().is_empty()) {
                    obj.insert("doc".into(), json!(doc));
                }
                JsonValue::Object(obj)
            })
            .collect();
        root.insert("natives".into(), JsonValue::Array(native_values));
        serde_json::to_string_pretty(&JsonValue::Object(root))
            .map_err(|error| format!("Could not serialize native manifest: {error}"))
    }

    /// Parse and validate a versioned native module manifest from JSON.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let value: JsonValue = serde_json::from_str(text)
            .map_err(|error| format!("Invalid native manifest JSON: {error}"))?;
        let obj = value
            .as_object()
            .ok_or_else(|| "Native manifest root must be a JSON object".to_string())?;
        let schema_version = obj
            .get("schemaVersion")
            .and_then(JsonValue::as_u64)
            .ok_or_else(|| "Native manifest is missing numeric 'schemaVersion'".to_string())?;
        if schema_version != MANIFEST_SCHEMA_VERSION as u64 {
            return Err(format!(
                "Unsupported native manifest schemaVersion {schema_version} (expected {MANIFEST_SCHEMA_VERSION})"
            ));
        }
        let framework = obj
            .get("framework")
            .and_then(JsonValue::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "Native manifest is missing non-empty 'framework'".to_string())?
            .to_string();
        let optional_string = |key: &str| -> Result<Option<String>, String> {
            match obj.get(key) {
                None | Some(JsonValue::Null) => Ok(None),
                Some(JsonValue::String(s)) => Ok(Some(s.clone())),
                Some(_) => Err(format!("Native manifest field '{key}' must be a string")),
            }
        };
        let module = optional_string("module")?;
        let module_path = optional_string("modulePath")?;
        let module_source = optional_string("moduleSource")?;
        let natives_value = obj
            .get("natives")
            .and_then(JsonValue::as_array)
            .ok_or_else(|| "Native manifest is missing array 'natives'".to_string())?;

        let mut natives = Vec::with_capacity(natives_value.len());
        let mut seen = HashMap::new();
        for (index, item) in natives_value.iter().enumerate() {
            let entry = item
                .as_object()
                .ok_or_else(|| format!("Native manifest entry #{index} must be a JSON object"))?;
            let name = entry
                .get("name")
                .and_then(JsonValue::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| format!("Native manifest entry #{index} has empty 'name'"))?
                .to_string();
            let key = name.to_ascii_lowercase();
            if seen.insert(key, index).is_some() {
                return Err(format!(
                    "Duplicate native function '{name}' in manifest for framework '{framework}'"
                ));
            }
            let raw_params = entry
                .get("parameters")
                .and_then(JsonValue::as_array)
                .ok_or_else(|| {
                    format!("Native manifest entry '{name}' is missing array 'parameters'")
                })?;
            let mut parameters = Vec::with_capacity(raw_params.len());
            let mut parameter_names = Vec::with_capacity(raw_params.len());
            for (p_index, param) in raw_params.iter().enumerate() {
                let param_obj = param.as_object().ok_or_else(|| {
                    format!("Parameter #{p_index} of '{name}' must be a JSON object")
                })?;
                let ty = param_obj
                    .get("type")
                    .ok_or_else(|| format!("Parameter #{p_index} of '{name}' is missing 'type'"))
                    .and_then(declared_type_from_json)?;
                let param_name = match param_obj.get("name") {
                    None | Some(JsonValue::Null) => String::new(),
                    Some(JsonValue::String(s)) => s.clone(),
                    Some(_) => {
                        return Err(format!(
                            "Parameter #{p_index} 'name' of '{name}' must be a string"
                        ));
                    }
                };
                parameters.push(ty);
                parameter_names.push(param_name);
            }
            let return_type = match entry.get("returnType") {
                None | Some(JsonValue::Null) => None,
                Some(ty) => Some(declared_type_from_json(ty)?),
            };
            let doc = match entry.get("doc") {
                None | Some(JsonValue::Null) => None,
                Some(JsonValue::String(s)) => Some(s.clone()),
                Some(_) => {
                    return Err(format!(
                        "Native manifest entry '{name}' field 'doc' must be a string"
                    ));
                }
            };
            natives.push(NativeManifestEntry {
                signature: NativeSignature {
                    name,
                    parameters,
                    return_type,
                },
                parameter_names,
                doc,
            });
        }

        natives.sort_by(|a, b| {
            a.signature
                .name
                .to_ascii_lowercase()
                .cmp(&b.signature.name.to_ascii_lowercase())
                .then_with(|| a.signature.name.cmp(&b.signature.name))
        });

        Ok(Self {
            schema_version: MANIFEST_SCHEMA_VERSION,
            framework,
            module,
            module_path,
            module_source,
            natives,
        })
    }
}

pub fn format_declared_type(ty: &DeclaredType) -> String {
    match ty {
        DeclaredType::Simple(simple) => simple.to_string(),
        DeclaredType::Struct(name) => name.clone(),
        DeclaredType::TextFile => "Fichier texte".into(),
        DeclaredType::BinaryFile(name) => format!("Fichier binaire de {name}"),
        DeclaredType::Array(array) => {
            let dims = array
                .dimensions
                .iter()
                .map(|(l, u)| format!("{l}..{u}"))
                .collect::<Vec<_>>()
                .join(", ");
            format!("tableau[{dims}] de {}", array.element_type)
        }
    }
}

fn declared_type_to_json(ty: &DeclaredType) -> JsonValue {
    match ty {
        DeclaredType::Simple(simple) => json!(simple.to_string()),
        DeclaredType::Struct(name) => json!(name),
        DeclaredType::TextFile => json!("Fichier texte"),
        DeclaredType::BinaryFile(name) => json!({ "kind": "binaryFile", "name": name }),
        DeclaredType::Array(array) => {
            let dims: Vec<JsonValue> = array
                .dimensions
                .iter()
                .map(|(l, u)| json!([l, u]))
                .collect();
            let elem = match &array.element_type {
                ArrayElementType::Simple(simple) => json!(simple.to_string()),
                ArrayElementType::Struct(name) => json!({ "kind": "struct", "name": name }),
            };
            json!({
                "kind": "array",
                "dimensions": dims,
                "elementType": elem
            })
        }
    }
}

fn declared_type_from_json(value: &JsonValue) -> Result<DeclaredType, String> {
    if let Some(text) = value.as_str() {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return Err("Type name cannot be empty".into());
        }
        if let Some(simple) = SimpleType::parse(trimmed) {
            return Ok(DeclaredType::Simple(simple));
        }
        if trimmed.eq_ignore_ascii_case("Fichier texte") {
            return Ok(DeclaredType::TextFile);
        }
        return Ok(DeclaredType::Struct(trimmed.to_string()));
    }
    let obj = value
        .as_object()
        .ok_or_else(|| "Declared type must be a string or object".to_string())?;
    let kind = obj
        .get("kind")
        .and_then(JsonValue::as_str)
        .ok_or_else(|| "Structured type object must specify 'kind'".to_string())?;
    match kind {
        "struct" => {
            let name = obj
                .get("name")
                .and_then(JsonValue::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "Struct type must specify non-empty 'name'".to_string())?;
            Ok(DeclaredType::Struct(name.to_string()))
        }
        "binaryFile" => {
            let name = obj
                .get("name")
                .and_then(JsonValue::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "Binary file type must specify non-empty 'name'".to_string())?;
            Ok(DeclaredType::BinaryFile(name.to_string()))
        }
        "array" => {
            let raw_dims = obj
                .get("dimensions")
                .and_then(JsonValue::as_array)
                .filter(|d| !d.is_empty())
                .ok_or_else(|| "Array type must specify non-empty 'dimensions'".to_string())?;
            let mut dimensions = Vec::with_capacity(raw_dims.len());
            for dim in raw_dims {
                let pair = dim
                    .as_array()
                    .filter(|p| p.len() == 2)
                    .ok_or_else(|| "Array dimension must be a [lower, upper] pair".to_string())?;
                let lower = pair[0]
                    .as_i64()
                    .ok_or_else(|| "Array lower bound must be an integer".to_string())?;
                let upper = pair[1]
                    .as_i64()
                    .ok_or_else(|| "Array upper bound must be an integer".to_string())?;
                if lower > upper {
                    return Err(format!(
                        "Array lower bound {lower} must not exceed upper bound {upper}"
                    ));
                }
                dimensions.push((lower, upper));
            }
            let raw_elem = obj
                .get("elementType")
                .ok_or_else(|| "Array type must specify 'elementType'".to_string())?;
            let element_type = match declared_type_from_json(raw_elem)? {
                DeclaredType::Simple(simple) => ArrayElementType::Simple(simple),
                DeclaredType::Struct(name) => ArrayElementType::Struct(name),
                _ => {
                    return Err(
                        "Array element type must be a simple type or struct name".to_string()
                    );
                }
            };
            Ok(DeclaredType::Array(ArrayType {
                dimensions,
                element_type,
            }))
        }
        other => Err(format!("Unknown declared type kind '{other}'")),
    }
}

/// Optional static signature metadata for a registered native call. `None` return type denotes
/// a procedure. Native functions without metadata remain usable at runtime but are not statically
/// checked by the semantic analyzer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeSignature {
    pub name: String,
    pub parameters: Vec<DeclaredType>,
    pub return_type: Option<DeclaredType>,
}

impl NativeRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a function by a case-insensitive name. Re-registering a name replaces it.
    pub fn register<F>(&mut self, name: impl Into<String>, function: F) -> Result<(), String>
    where
        F: for<'a> Fn(&mut NativeContext<'a>, &[Value], Span) -> Result<Value, Diagnostic>
            + 'static,
    {
        let name = name.into();
        self.insert(name, None, function)
    }

    /// Register a native call and its static Algo signature. Parameter types use normal Algo
    /// types, so the semantic analyzer can validate calls from imported framework modules.
    pub fn register_typed<F>(
        &mut self,
        name: impl Into<String>,
        parameters: Vec<DeclaredType>,
        return_type: Option<DeclaredType>,
        function: F,
    ) -> Result<(), String>
    where
        F: for<'a> Fn(&mut NativeContext<'a>, &[Value], Span) -> Result<Value, Diagnostic>
            + 'static,
    {
        self.insert(name.into(), Some((parameters, return_type)), function)
    }

    fn insert<F>(
        &mut self,
        name: String,
        signature: Option<(Vec<DeclaredType>, Option<DeclaredType>)>,
        function: F,
    ) -> Result<(), String>
    where
        F: for<'a> Fn(&mut NativeContext<'a>, &[Value], Span) -> Result<Value, Diagnostic>
            + 'static,
    {
        if name.trim().is_empty() {
            return Err("Native function name cannot be empty".into());
        }
        if crate::builtins::is_builtin(&name) {
            return Err(format!(
                "Native function '{}' conflicts with an Algo built-in",
                name
            ));
        }
        let key = name.to_ascii_lowercase();
        self.functions.insert(key.clone(), Rc::new(function));
        match signature {
            Some((parameters, return_type)) => {
                self.signatures.insert(
                    key,
                    NativeSignature {
                        name,
                        parameters,
                        return_type,
                    },
                );
            }
            None => {
                self.signatures.remove(&key);
            }
        }
        Ok(())
    }

    /// Attach optional parameter names and documentation to an already registered native call.
    pub fn set_metadata(
        &mut self,
        name: &str,
        parameter_names: Vec<String>,
        doc: Option<String>,
    ) -> Result<(), String> {
        let key = name.to_ascii_lowercase();
        if !self.functions.contains_key(&key) {
            return Err(format!("Native function '{}' is not registered", name));
        }
        self.docs.insert(
            key,
            NativeMetadata {
                parameter_names,
                doc,
            },
        );
        Ok(())
    }

    pub fn signatures(&self) -> Vec<NativeSignature> {
        let mut signatures: Vec<NativeSignature> = self.signatures.values().cloned().collect();
        signatures.sort_by(|a, b| {
            a.name
                .to_ascii_lowercase()
                .cmp(&b.name.to_ascii_lowercase())
                .then_with(|| a.name.cmp(&b.name))
        });
        signatures
    }

    /// Return an import-scoped registry after confirming that every declared native has a
    /// registered implementation with the same signature. Unimported natives are excluded.
    pub fn for_signatures(&self, declared: &[NativeSignature]) -> Result<Self, String> {
        let mut filtered = Self::new();
        for signature in declared {
            let key = signature.name.to_ascii_lowercase();
            if !self.functions.contains_key(&key) {
                return Err(format!(
                    "Native declaration '{}' has no registered implementation",
                    signature.name
                ));
            }
            let implementation = self.signatures.get(&key).ok_or_else(|| {
                format!(
                    "Native implementation '{}' has no typed signature",
                    signature.name
                )
            })?;
            if implementation != signature {
                return Err(format!(
                    "Native signature mismatch for '{}': declaration {:?}, implementation {:?}",
                    signature.name, signature, implementation
                ));
            }
            filtered
                .functions
                .insert(key.clone(), self.functions[&key].clone());
            filtered
                .signatures
                .insert(key.clone(), implementation.clone());
            if let Some(meta) = self.docs.get(&key) {
                filtered.docs.insert(key, meta.clone());
            }
        }
        Ok(filtered)
    }

    /// Build a versioned, deterministic manifest directly from this registry's typed registrations.
    pub fn manifest(
        &self,
        framework: impl Into<String>,
        module: Option<String>,
        module_path: Option<String>,
        module_source: Option<String>,
    ) -> NativeModuleManifest {
        let mut natives: Vec<NativeManifestEntry> = self
            .signatures
            .iter()
            .map(|(key, signature)| {
                let meta = self.docs.get(key);
                NativeManifestEntry {
                    signature: signature.clone(),
                    parameter_names: meta.map(|m| m.parameter_names.clone()).unwrap_or_default(),
                    doc: meta.and_then(|m| m.doc.clone()),
                }
            })
            .collect();
        natives.sort_by(|a, b| {
            a.signature
                .name
                .to_ascii_lowercase()
                .cmp(&b.signature.name.to_ascii_lowercase())
                .then_with(|| a.signature.name.cmp(&b.signature.name))
        });
        NativeModuleManifest {
            schema_version: MANIFEST_SCHEMA_VERSION,
            framework: framework.into(),
            module,
            module_path,
            module_source,
            natives,
        }
    }

    pub(crate) fn get(&self, name: &str) -> Option<Rc<NativeFn>> {
        self.functions.get(&name.to_ascii_lowercase()).cloned()
    }
}

pub(crate) enum NativeCallbackAction<'a> {
    Invoke {
        function: &'a str,
        arguments: &'a [Value],
        span: Span,
    },
    InvokeProcedure {
        procedure: &'a str,
        arguments: &'a [Value],
        span: Span,
    },
    ValidateProcedure {
        procedure: &'a str,
        parameters: &'a [DeclaredType],
        span: Span,
    },
    Validate {
        function: &'a str,
        parameters: &'a [DeclaredType],
        return_type: Option<&'a DeclaredType>,
        span: Span,
    },
}

/// Safe services available during one native call. Callback invocation is synchronous and runs
/// on the same thread and runtime as the Algo program.
pub struct NativeContext<'a> {
    io: &'a mut dyn IOHandler,
    working_directory: &'a Path,
    callback: &'a mut dyn FnMut(
        NativeCallbackAction<'_>,
        &mut dyn IOHandler,
    ) -> Result<Value, Diagnostic>,
}

impl<'a> NativeContext<'a> {
    pub(crate) fn new(
        io: &'a mut dyn IOHandler,
        working_directory: &'a Path,
        callback: &'a mut dyn FnMut(
            NativeCallbackAction<'_>,
            &mut dyn IOHandler,
        ) -> Result<Value, Diagnostic>,
    ) -> Self {
        Self {
            io,
            working_directory,
            callback,
        }
    }

    pub fn write_line(&mut self, text: &str) -> Result<(), Diagnostic> {
        self.io.write_line(text)
    }
    pub fn read_line(&mut self) -> Result<Option<String>, Diagnostic> {
        self.io.read_line()
    }
    pub fn working_directory(&self) -> &Path {
        self.working_directory
    }

    /// Invoke a named Algo function with owned values. `var` parameters cannot be supplied by
    /// native callbacks because a native value is not an assignable Algo lvalue.
    pub fn invoke_callback(
        &mut self,
        function: &str,
        arguments: &[Value],
        span: Span,
    ) -> Result<Value, Diagnostic> {
        (self.callback)(
            NativeCallbackAction::Invoke {
                function,
                arguments,
                span,
            },
            self.io,
        )
    }

    /// Validate that a named Algo function exists with compatible parameter and return types
    /// and no `var` parameters, without invoking it.
    pub fn validate_callback(
        &mut self,
        function: &str,
        parameters: &[DeclaredType],
        return_type: Option<&DeclaredType>,
        span: Span,
    ) -> Result<(), Diagnostic> {
        (self.callback)(
            NativeCallbackAction::Validate {
                function,
                parameters,
                return_type,
                span,
            },
            self.io,
        )
        .map(|_| ())
    }

    /// Invoke an Algo procedure using owned native values on the current interpreter thread.
    pub fn invoke_procedure_callback(
        &mut self,
        procedure: &str,
        arguments: &[Value],
        span: Span,
    ) -> Result<(), Diagnostic> {
        (self.callback)(
            NativeCallbackAction::InvokeProcedure {
                procedure,
                arguments,
                span,
            },
            self.io,
        )
        .map(|_| ())
    }
    /// Validate an Algo procedure callback signature without invoking it.
    pub fn validate_procedure_callback(
        &mut self,
        procedure: &str,
        parameters: &[DeclaredType],
        span: Span,
    ) -> Result<(), Diagnostic> {
        (self.callback)(
            NativeCallbackAction::ValidateProcedure {
                procedure,
                parameters,
                span,
            },
            self.io,
        )
        .map(|_| ())
    }

    /// Run a synchronous host application lifecycle. `process` returns `true` to continue and
    /// `false` for graceful shutdown. `shutdown` runs after initialization or event processing,
    /// including when either returns an error; the first error is preserved.
    pub fn run_application<I, P, S>(
        &mut self,
        initialize: I,
        mut process: P,
        shutdown: S,
    ) -> Result<(), Diagnostic>
    where
        I: FnOnce(&mut Self) -> Result<(), Diagnostic>,
        P: FnMut(&mut Self) -> Result<bool, Diagnostic>,
        S: FnOnce(&mut Self) -> Result<(), Diagnostic>,
    {
        let result = (|| {
            initialize(self)?;
            while process(self)? {}
            Ok(())
        })();
        let cleanup = shutdown(self);
        result.and(cleanup)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_rejects_builtin_collisions_without_adding_language_overrides() {
        let mut registry = NativeRegistry::new();
        assert!(
            registry
                .register("ABS", |_context, _arguments, span| {
                    Ok(Value::Integer(span.start as i64))
                })
                .is_err()
        );
        assert!(
            registry
                .register("", |_context, _arguments, _span| Ok(Value::Integer(0)))
                .is_err()
        );
    }
}
