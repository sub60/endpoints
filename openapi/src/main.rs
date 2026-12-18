//! Prints the OpenAPI 3.1 document describing the sub60 domain named by its
//! first argument.

use core::iter;
use std::collections::BTreeMap;
use std::{env, process};

use http::StatusCode;
use schemars::JsonSchema;
use schemars::generate::{Contract, SchemaGenerator, SchemaSettings};
use serde_json::map::Entry;
use serde_json::{Map, Value, json};
use sub60_endpoint::error::RequestError;
use sub60_endpoint::{
    Body,
    Case,
    Endpoint,
    EndpointVisitor,
    Head,
    PathParams,
    Representation,
    Response,
    WithStatus,
};

const DOMAINS: &[Domain] = &[Domain {
    name: "api",
    title: "Sub60 API",
    visit_endpoints: sub60_endpoints_api::visit_endpoints,
}];

struct Domain {
    /// The domain's name on the command line.
    name: &'static str,

    /// The title of the domain's OpenAPI document.
    title: &'static str,

    /// Calls the visitor on each of the domain's endpoints.
    visit_endpoints: fn(&mut OpenApiBuilder),
}

fn main() {
    let name = env::args().nth(1).unwrap_or_default();

    let Some(domain) = DOMAINS.iter().find(|domain| domain.name == name) else {
        let names =
            DOMAINS.iter().map(|domain| domain.name).collect::<Vec<_>>();
        eprintln!("usage: sub60-endpoints-openapi <{}>", names.join("|"));
        process::exit(2);
    };

    println!("{:#}", document(domain));
}

fn document(domain: &Domain) -> Value {
    let schema_generator = |contract| {
        SchemaSettings::draft2020_12()
            .with(|settings| {
                settings.definitions_path = "/components/schemas".into();
                settings.contract = contract;
            })
            .into_generator()
    };

    let mut builder = OpenApiBuilder {
        requests: schema_generator(Contract::Deserialize),
        responses: schema_generator(Contract::Serialize),
        paths: Map::new(),
    };

    (domain.visit_endpoints)(&mut builder);

    let mut schemas = builder.requests.take_definitions(true);

    for (name, schema) in builder.responses.take_definitions(true) {
        match schemas.entry(name) {
            Entry::Vacant(entry) => {
                entry.insert(schema);
            },
            Entry::Occupied(entry) => assert_eq!(
                *entry.get(),
                schema,
                "`{}` is serialized differently than it's deserialized, so \
                 its schemas in requests and responses need different names",
                entry.key(),
            ),
        }
    }

    json!({
        "openapi": "3.1.0",
        "info": {
            "title": domain.title,
            "version": env!("CARGO_PKG_VERSION"),
        },
        "paths": builder.paths,
        "components": {
            "schemas": schemas,
        },
    })
}

struct OpenApiBuilder {
    requests: SchemaGenerator,
    responses: SchemaGenerator,
    paths: Map<String, Value>,
}

impl OpenApiBuilder {
    /// Returns an OpenAPI parameter in `location` for each property of `P`'s
    /// schema.
    fn parameters<P: JsonSchema>(&mut self, location: &str) -> Vec<Value> {
        let schema = P::json_schema(&mut self.requests);
        let schema = schema.as_value();
        let required = schema.get("required").and_then(Value::as_array);

        // A flattened enum's variants are the schema's alternatives. Their
        // properties are optional parameters, since OpenAPI can't require one
        // of several.
        let alternatives = ["anyOf", "oneOf"]
            .into_iter()
            .filter_map(|key| schema.get(key).and_then(Value::as_array))
            .flatten();

        let mut properties = BTreeMap::new();

        for object in iter::once(schema).chain(alternatives) {
            let object_properties =
                object.get("properties").and_then(Value::as_object);

            for (name, schema) in object_properties.into_iter().flatten() {
                properties.entry(name).or_insert(schema);
            }
        }

        properties
            .into_iter()
            .map(|(name, schema)| {
                json!({
                    "name": name,
                    "in": location,
                    "required": required.is_some_and(|required| {
                        required.contains(&json!(name))
                    }),
                    // Neither a query string nor a header can hold a `null`,
                    // so an `Option` field that's `None` is left out.
                    "schema": without_null(schema.clone()),
                })
            })
            .collect()
    }

    fn responses(
        &mut self,
        endpoint: impl Representation<Case = WithStatus<Case>>,
    ) -> Value {
        let mut by_status = BTreeMap::<StatusCode, Vec<Case>>::new();
        endpoint.visit(
            &mut self.responses,
            &mut |WithStatus { status, body }| {
                by_status.entry(status).or_default().push(body);
            },
        );

        // OpenAPI excludes explicit statuses from the default response.
        RequestError::response_repr().visit(
            &mut self.responses,
            &mut |WithStatus { status, body }| {
                let cases = by_status.entry(status).or_default();
                if !cases.iter().any(|case| case.content == body.content) {
                    cases.push(body);
                }
            },
        );
        let mut responses = Map::new();
        for (status, cases) in by_status {
            let reason = status.canonical_reason().unwrap_or(status.as_str());
            let description = match cases.as_slice() {
                [case] => case.description.map(str::to_owned).or_else(|| {
                    let schema = &case.content.as_ref()?.value;
                    schema_description(schema.as_value(), &self.responses)
                }),
                _ => None,
            };
            let mut response = json!({
                "description": description.as_deref().unwrap_or(reason),
            });
            if let Some(content) = content(cases, &self.responses) {
                response["content"] = content;
            }
            responses.insert(status.as_str().to_owned(), response);
        }

        responses.into()
    }
}

impl EndpointVisitor for OpenApiBuilder {
    fn visit<E: Endpoint>(&mut self) {
        let mut operation = Map::new();

        let mut path_params = Vec::new();
        <E::Head as Head>::Path::param_schemas(
            &mut self.requests,
            &mut path_params,
        );

        let mut parameters = path_params
            .into_iter()
            .map(|(name, schema)| {
                json!({
                    "name": name,
                    "in": "path",
                    "required": true,
                    "schema": schema,
                })
            })
            .collect::<Vec<_>>();

        parameters.extend(self.parameters::<<E::Head as Head>::Query>("query"));

        parameters
            .extend(self.parameters::<<E::Head as Head>::Headers>("header"));

        if !parameters.is_empty() {
            operation.insert("parameters".to_owned(), parameters.into());
        }

        let mut request = Vec::new();
        E::Body::body_repr()
            .visit(&mut self.requests, &mut |case| request.push(case));
        let required = request.iter().all(|case| case.content.is_some());
        if let Some(content) = content(request, &self.requests) {
            operation.insert(
                "requestBody".to_owned(),
                json!({
                    "required": required,
                    "content": content,
                }),
            );
        }

        operation.insert(
            "responses".to_owned(),
            self.responses(E::Response::response_repr()),
        );

        let path_item = self
            .paths
            .entry(E::PATH)
            .or_insert_with(|| Value::Object(Map::new()));

        if let Value::Object(path_item) = path_item {
            path_item.insert(
                E::METHOD.as_str().to_ascii_lowercase(),
                operation.into(),
            );
        }
    }
}

fn content(cases: Vec<Case>, generator: &SchemaGenerator) -> Option<Value> {
    let mut formats = BTreeMap::<_, Vec<Value>>::new();
    for case in cases {
        let Some(body) = case.content else { continue };
        let mut schema = Value::from(body.value);
        if let Some(description) = case.description
            && schema_description(&schema, generator).as_deref()
                != Some(description)
        {
            schema["description"] = description.into();
        }
        formats.entry(body.media_type).or_default().push(schema);
    }

    if formats.is_empty() {
        return None;
    }
    let mut content = Map::new();
    for (media_type, mut schemas) in formats {
        let schema = if schemas.len() == 1 {
            schemas.remove(0)
        } else {
            json!({ "oneOf": schemas })
        };
        content.insert(media_type.to_owned(), json!({ "schema": schema }));
    }
    Some(content.into())
}

fn schema_description(
    schema: &Value,
    generator: &SchemaGenerator,
) -> Option<String> {
    schema
        .get("description")
        .or_else(|| {
            let name = schema.get("$ref")?.as_str()?.rsplit('/').next()?;
            generator.definitions().get(name)?.get("description")
        })
        .and_then(Value::as_str)
        .map(str::to_owned)
}

/// Returns `schema` with `null` removed from the values it allows.
fn without_null(mut schema: Value) -> Value {
    let Some(object) = schema.as_object_mut() else {
        return schema;
    };

    if let Some(ty) = object.get_mut("type")
        && let Value::Array(types) = ty
    {
        types.retain(|ty| ty != "null");
        if types.len() == 1 {
            let only = types.remove(0);
            *ty = only;
        }
    }

    if let Some(Value::Array(variants)) = object.get_mut("anyOf") {
        variants.retain(|variant| *variant != json!({ "type": "null" }));
        if let [Value::Object(only)] = variants.as_mut_slice() {
            let only = core::mem::take(only);
            object.remove("anyOf");
            object.extend(only);
        }
    }

    schema
}

#[cfg(test)]
mod tests {
    use super::{DOMAINS, document};

    #[test]
    fn request_errors_share_statuses_with_endpoint_errors() {
        let doc = document(&DOMAINS[0]);
        let paths = &doc["paths"];
        let errors = &paths["/tokens"]["post"]["responses"]["400"]["content"]
            ["application/json"]["schema"]["oneOf"];
        let codes = errors
            .as_array()
            .expect("alternatives")
            .iter()
            .map(|schema| {
                schema["properties"]["code"]["const"]
                    .as_str()
                    .expect("error code")
            })
            .collect::<Vec<_>>();
        assert_eq!(
            codes,
            [
                "not_a_personal_account",
                "expires_in_the_past",
                "invalid_request"
            ]
        );

        let missing = &paths["/access"]["get"]["responses"]["404"];
        assert_eq!(
            missing["content"]["application/json"]["schema"]["properties"]
                ["code"]["const"],
            "not_found"
        );
        assert!(
            missing["description"]
                .as_str()
                .expect("description")
                .starts_with("The resource or the principal")
        );

        for methods in paths.as_object().expect("paths").values() {
            for operation in methods.as_object().expect("methods").values() {
                let responses = &operation["responses"];
                assert!(responses.get("default").is_none());
                for code in ["400", "404", "405", "413", "415", "500"] {
                    assert!(responses.get(code).is_some(), "missing {code}");
                }
            }
        }
    }
}
