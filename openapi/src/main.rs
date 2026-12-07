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
use sub60_endpoints_common::body::{Body, Json, WithMessage};
use sub60_endpoints_common::error::RequestError;
use sub60_endpoints_common::request::Head;
use sub60_endpoints_common::response::{
    Response,
    ResponseVisitor,
    WithStatusOf,
};
use sub60_endpoints_common::{Endpoint, EndpointVisitor, PathParams};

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

    let document = json!({
        "openapi": "3.1.0",
        "info": {
            "title": domain.title,
            "version": env!("CARGO_PKG_VERSION"),
        },
        "paths": builder.paths,
        "components": {
            "schemas": schemas,
        },
    });

    println!("{document:#}");
}

struct OpenApiBuilder {
    requests: SchemaGenerator,
    responses: SchemaGenerator,
    paths: Map<String, Value>,
}

struct ResponsesBuilder<'a> {
    generator: &'a mut SchemaGenerator,
    responses: &'a mut Map<String, Value>,
}

struct BodiesCollector<'a> {
    generator: &'a mut SchemaGenerator,
    media_type: Option<&'static str>,
    schemas: Vec<Value>,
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
}

impl EndpointVisitor for OpenApiBuilder {
    #[expect(clippy::too_many_lines)]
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

        if let Some(content) = body_content::<E::Body>(&mut self.requests) {
            operation.insert(
                "requestBody".to_owned(),
                json!({ "required": true, "content": content }),
            );
        }

        let mut responses = Map::new();

        let mut builder = ResponsesBuilder {
            generator: &mut self.responses,
            responses: &mut responses,
        };

        E::Response::visit(&mut builder);
        E::Error::visit(&mut builder);

        let mut request_errors = BodiesCollector {
            generator: &mut self.responses,
            media_type: None,
            schemas: Vec::new(),
        };

        WithStatusOf::<Json<WithMessage<RequestError>>>::visit(
            &mut request_errors,
        );

        let mut failure = json!({
            "description": "The request failed before reaching the endpoint.",
        });

        if let Some(media_type) = request_errors.media_type {
            let schema = json!({ "anyOf": request_errors.schemas });
            failure["content"] = content(media_type, schema);
        }

        responses.insert("default".to_owned(), failure);

        operation.insert("responses".to_owned(), responses.into());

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

impl ResponseVisitor for BodiesCollector<'_> {
    fn visit<B: Body>(&mut self, _: StatusCode, _: Option<&'static str>) {
        let Some(media_type) = B::MEDIA_TYPE else { return };

        assert!(
            self.media_type.is_none_or(|previous| previous == media_type),
            "the request errors have bodies of different media types",
        );

        self.media_type = Some(media_type);
        self.schemas.push(B::schema(self.generator).into());
    }
}

impl ResponseVisitor for ResponsesBuilder<'_> {
    fn visit<B: Body>(
        &mut self,
        status: StatusCode,
        description: Option<&'static str>,
    ) {
        let reason = status.canonical_reason().unwrap_or(status.as_str());

        let Some(response) = self.responses.get_mut(status.as_str()) else {
            let description = description.unwrap_or(reason);
            let mut response = json!({ "description": description });

            if let Some(content) = body_content::<B>(self.generator) {
                response["content"] = content;
            }

            self.responses.insert(status.as_str().to_owned(), response);
            return;
        };

        assert!(
            !status.is_success(),
            "an endpoint has two successful responses with status code \
             {status}",
        );

        // The first error's description doesn't describe the others.
        response["description"] = reason.into();

        let schema = B::MEDIA_TYPE
            .and_then(|media_type| {
                response.pointer_mut(&format!(
                    "/content/{}/schema",
                    media_type.replace('~', "~0").replace('/', "~1"),
                ))
            })
            .unwrap_or_else(|| {
                panic!(
                    "an endpoint has two errors with status code {status} \
                     whose bodies have different media types",
                )
            });

        let new = Value::from(B::schema(self.generator));

        match schema.get_mut("oneOf").and_then(Value::as_array_mut) {
            Some(schemas) => schemas.push(new),
            None => *schema = json!({ "oneOf": [schema.take(), new] }),
        }
    }
}

fn body_content<B: Body>(generator: &mut SchemaGenerator) -> Option<Value> {
    B::MEDIA_TYPE.map(|media_type| content(media_type, B::schema(generator)))
}

fn content(media_type: &str, schema: impl serde::Serialize) -> Value {
    let mut content = Map::new();
    content.insert(media_type.to_owned(), json!({ "schema": schema }));
    content.into()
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
