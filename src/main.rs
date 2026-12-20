use std::io::prelude::*;
use std::net::{TcpListener, TcpStream};

mod types;
use types::{HttpMethod, HttpRequest};

mod router;
use router::Router;

mod traffic_log;

mod config;
use config::Config;
mod database;
mod favorite;
mod manifest;

fn get_request(stream: &mut TcpStream, str: &mut String) {
    let mut buffer = [0; 1024];
    let size = stream.read(&mut buffer).unwrap();
    *str = String::from_utf8_lossy(&buffer[..size]).into_owned();
}

fn parse_request(request_string: &str) -> HttpRequest {
    let lines: Vec<&str> = request_string.split("\r\n").collect();
    let mut request = HttpRequest::new();

    // 1 行目には必ずメソッドとパスが書かれている
    if let Some(request_line) = lines.first() {
        let parts: Vec<&str> = request_line.split_whitespace().collect();
        if parts.len() >= 2 {
            println!("Method: {}, Path: {}", parts[0], parts[1]);
            request.method = match parts[0] {
                "GET" => HttpMethod::Get,
                "POST" => HttpMethod::Post,
                "PUT" => HttpMethod::Put,
                "DELETE" => HttpMethod::Delete,
                _ => HttpMethod::None,
            };
            request.path = parts[1].to_string();
        }
    }

    request
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080").unwrap();
    let config = Config::load_from_json("./server_config.json");
    let router = Router::new(config);

    println!("running server");
    for stream in listener.incoming() {
        let mut stream = stream.unwrap();

        println!(
            "Connection established from: {}",
            stream.peer_addr().unwrap()
        );

        let mut request_string = String::new();
        get_request(&mut stream, &mut request_string);
        println!("Request:\n{}", request_string);

        let request = parse_request(&request_string);

        println!("Start sending response\n");
        router.route(&request, &mut stream);
        println!("Sent request\n");
    }
}
