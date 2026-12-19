pub enum HttpMethod {
    None,
    Get,
    Post,
    Put,
    Delete,
}

pub struct HttpRequest {
    pub method: HttpMethod,
    pub path: String,
}

impl HttpRequest {
    pub fn new() -> Self {
        HttpRequest {
            method: HttpMethod::None,
            path: String::new(),
        }
    }
}
