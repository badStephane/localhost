use std::fs;
use serde::Deserialize;

// Define the custom error enum
#[derive(Debug)]
pub enum HttpStatus {
    BadRequest,          // 400
    Forbidden,           // 403
    NotFound,            // 404
    MethodNotAllowed,    // 405
    PayloadTooLarge,     // 413
    InternalServerError, // 500
    Ok, //201
}

impl HttpStatus {
    pub fn status_code(&self) -> u16 {
        match self {
            HttpStatus::BadRequest => 400,
            HttpStatus::Forbidden => 403,
            HttpStatus::NotFound => 404,
            HttpStatus::MethodNotAllowed => 405,
            HttpStatus::PayloadTooLarge => 413,
            HttpStatus::InternalServerError => 500,
            HttpStatus::Ok => 201,
        }
    }
    pub fn status_message(&self) -> &str {
        match self {
            HttpStatus::BadRequest => "Bad request",
            HttpStatus::Forbidden => "Forbidden",
            HttpStatus::NotFound => "Not found",
            HttpStatus::MethodNotAllowed => "Method not allowed",
            HttpStatus::PayloadTooLarge => "Payload too large",
            HttpStatus::InternalServerError => "Internal Server Error",
            HttpStatus::Ok => "ok",
        }
    }
}

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub servers: Vec<Server>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Server {
    pub name: String,
    pub address: String,
    pub default_response: String,
    pub redirect_to: String,
    pub ports: Vec<u16>,
    pub routes: Vec<Route>,
    pub errors: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Route {
    pub route: String,
    pub methods: Vec<String>,
    pub file_response: String,
    pub directory: String,
}

pub fn get_config() -> Config {
    let filename = "config.yml";
    let config = fs::read_to_string(filename).expect("error reading file");
    return serde_yaml::from_str(&config).expect("error parsing file");
}
pub fn find_server_config_by_address(address: &str, config: &Config) -> Option<Server> {
    config.servers.iter()
        .find(|server| server.address == address)
        .cloned() 
}