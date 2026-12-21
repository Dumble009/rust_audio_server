use std::io::prelude::*;
use std::net::{TcpListener, TcpStream};

mod types;
use types::{HttpMethod, HttpRequest};

use std::sync::{Arc, Mutex};

mod router;
use router::Router;

mod traffic_log;

mod config;
use config::Config;
mod database;
mod favorite;
mod manifest;

fn get_request(stream: &mut TcpStream, str: &mut String) -> std::io::Result<usize> {
    let mut buffer = [0; 1024];
    let size = stream.read(&mut buffer)?;
    *str = String::from_utf8_lossy(&buffer[..size]).into_owned();

    Ok(size)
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
    let router = Arc::new(Router::new(config));

    println!("running server");
    for stream in listener.incoming() {
        let stream = Arc::new(Mutex::new(stream.unwrap()));

        {
            let router = Arc::clone(&router);
            let stream = Arc::clone(&stream);
            std::thread::spawn(move || {
                loop {
                    println!(
                        "Connection established from: {}",
                        stream.lock().unwrap().peer_addr().unwrap()
                    );

                    let mut request_string = String::new();
                    let res = get_request(&mut stream.lock().unwrap(), &mut request_string);

                    if res.is_err() {
                        break;
                    } else if let Ok(size) = res {
                        if size == 0 {
                            break;
                        }
                    }

                    println!("Request:\n{}", request_string);

                    let request = parse_request(&request_string);

                    println!("Start sending response\n");
                    router.route(&request, &mut stream.lock().unwrap());
                    println!("Sent request\n");
                }
            });
        }
    }
}
