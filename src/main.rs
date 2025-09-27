use std::fs;
use std::io::prelude::*;
use std::net::TcpListener;
use std::net::TcpStream;

fn main() {
    const SERVER_ADDRESS: &str = "127.0.0.1";
    const SERVER_PORT: &str = "7878";
    let listener = TcpListener::bind(format!("{}:{}", SERVER_ADDRESS, SERVER_PORT)).unwrap();
    println!("Server is running at port: {}", SERVER_PORT);
    for stream in listener.incoming() {
        let stream = stream.unwrap();
        handle_connection(stream);
    }
}

fn handle_connection(mut stream: TcpStream) {
    let mut buffer = [0; 1024];
    stream.read(&mut buffer).unwrap();
    let request = b"GET / HTTP/1.1\r\n"; // the starting b will produce a byte array of the string
    let (status_line, filename) = if buffer.starts_with(request) {
        ("HTTP/1.1 200 OK", "src/pages/index.html")
    } else {
        ("HTTP/1.1 404 NOT FOUND", "src/pages/404.html")
    };

    let html_file = fs::read_to_string(filename).unwrap();
    let response = format!(
        "{}\r\nContent-Length: {}\r\n\r\n{}",
        status_line,
        html_file.len(),
        html_file
    );
    stream.write(response.as_bytes()).unwrap();
    stream.flush().unwrap();
}
