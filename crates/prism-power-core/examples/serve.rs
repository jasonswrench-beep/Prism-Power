//! Development only: answers the interface's calls at /api/<command> on this computer, so the screens can run in a
//! browser against the real core (`cargo run --example serve`, then `npm run dev` in app/ui). The app doesn't include it.

use tiny_http::{Header, Response, Server};

fn main() {
    let server = Server::http("127.0.0.1:4318").expect("port 4318 is in use");
    println!("The core is answering on http://127.0.0.1:4318");
    for mut request in server.incoming_requests() {
        let mut body = String::new();
        let _ = request.as_reader().read_to_string(&mut body);
        let args = serde_json::from_str(&body).unwrap_or_default();
        let cmd = request.url().trim_start_matches("/api/").to_string();
        let (status, answer) = match prism_power_core::call(&cmd, args) {
            Ok(v) => (200, v),
            Err(e) => (422, e),
        };
        let json = Header::from_bytes("Content-Type", "application/json").unwrap();
        let _ = request.respond(Response::from_string(answer.to_string()).with_status_code(status).with_header(json));
    }
}
