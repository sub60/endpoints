```compile_fail,E0277
#[derive(sub60_endpoint::Status)]
#[status(http::StatusCode::NO_CONTENT)]
struct Deleted;
```

```compile_fail,E0277
use http::StatusCode;
#[derive(sub60_endpoint::Body)]
struct Deleted;
impl sub60_endpoint::Status for Deleted {
    type Codes = (StatusCode, StatusCode);

    fn statuses() -> Self::Codes {
        (StatusCode::OK, StatusCode::NO_CONTENT)
    }
}
```

```compile_fail
#[derive(sub60_endpoint::Body, sub60_endpoint::Status)]
enum Response {
    #[status(http::StatusCode::CREATED)]
    Created,
    AlreadyExists,
}
```

```compile_fail,E0277
#[derive(sub60_endpoint::Body)]
#[body(sub60_endpoint::format::Json)]
struct Count(u32);

#[derive(sub60_endpoint::Body, sub60_endpoint::Status)]
enum Response {
    Found(Count),
}
```
