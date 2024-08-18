use std::{io::{Read, Write}, net::TcpStream, path::Path};

use crate::{config::{find_server_config_by_address, Config, HttpStatus, Route, Server}, response::{ default_response, get_file_content, get_matched_path, send_error_response, send_response}};

pub fn handle_request(mut stream: TcpStream, config: Config) {
    let mut buffer = [0; 1024];
    
    // Lire la requête du flux
    let size = match stream.read(&mut buffer) {
        Ok(size) => size,
        Err(e) => {
            eprintln!("Failed to read from stream: {}", e);
            return;
        }
    };

    let request = String::from_utf8_lossy(&buffer[..size]);

    // Obtenir l'en-tête Host (adress)
    let (hostname, _) = match get_host_header(&request) {
        Some(header) => header,
        None => {
            println!("error 4: Bad Request");
            let response = "HTTP/1.1 400 Bad Request\r\n\r\n";
            if let Err(e) = stream.write_all(response.as_bytes()) {
                eprintln!("Failed to send response: {}", e);
            }
            return;
        }
    };

    // Trouver la configuration du serveur
    let server_config = match find_server_config_by_address(&hostname, &config) {
        Some(config) => config,
        None => {
            println!("error 3: unreachable");
            let response = "HTTP/1.1 500 Internal Server Error\r\n\r\n";
            if let Err(e) = stream.write_all(response.as_bytes()) {
                eprintln!("Failed to send response: {}", e);
            }
            return;
        }
    };

    // quand on n'a pas de route configuré pour le serveur, on affiche une reponse par defaut
    if server_config.routes.len() == 0{
        default_response(&mut stream, &server_config.default_response);
        return;
    }

    // Trouver la route correspondante
    let route = match match_route(&request, &server_config) {
        Ok(route) => route,
        Err(http_status) => {
          //  println!("error 2: 404");
            send_error_response(&server_config.errors, "405.html", &mut stream, http_status, "text/html");
            return;
        }
    };

    //Pour verifier que la methode est authorisée.
    match get_http_method(&request){
        Some(method)=>{
            if !route.methods.contains(&method){
                send_error_response(&server_config.errors, "405.html", &mut stream, HttpStatus::MethodNotAllowed, "text/html");
                return;
            }
        },
        None=>{
            println!("error 7: 500");
            send_error_response(&server_config.errors, "500.html", &mut stream, HttpStatus::MethodNotAllowed, "text/html");
            return;
        }
    }

    // affiche la reponse par defaut si c'est un repertoire.
     match get_matched_path(&server_config, &route.route) {
        Ok(path) => {
            let file = Path::new(&path);
            if file.is_dir(){
                default_response(&mut stream, &server_config.default_response);
                return;
            }
        },
        Err(http_status) => {
            println!("error 1: 500");
            send_error_response(&server_config.errors, "500.html", &mut stream, http_status, "text/html");
            return;
        }
    };
    
    // Lire le contenu du fichier
    let content = match get_file_content(&server_config, &route.route) {
        Ok(content) => content,
        Err(http_status) => {
            println!("error 1: 500");
            send_error_response(&server_config.errors, "500.html", &mut stream, http_status, "text/html");
            return;
        }
    };

    /* appel fonction pour uploader un fichier
     * appel fonction pour les cookies
     * appel fonction pour les sessions
     * appel fonction pour excuter python ou php
     * appelle fonction pour gerer la taille de la requete
     * appele fonction pour gerer les methodes
    */
    // Envoyer la réponse
    if let Err(e) = send_response(&mut stream, &content, HttpStatus::Ok, "text/html") {
        eprintln!("Failed to send response: {}", e);
    }
}

//to get hostname and port
pub fn get_host_header(request: &str) -> Option<(String, Option<u16>)> {
    for line in request.lines() {
        if line.starts_with("Host:") {
            let host_header = line.trim_start_matches("Host:").trim();
            let parts: Vec<&str> = host_header.split(':').collect();
            let domain = parts[0].to_string();
            let port = if parts.len() > 1 {
                parts[1].parse().ok()
            } else {
                None
            };

            return Some((domain, port));
        }
    }
    None
}

//to get method request
pub fn get_http_method(request: &str) -> Option<String> {
    let first_line = request.lines().next()?;
    let method = first_line.split_whitespace().next()?;
    Some(method.to_string())
}
// to get path
pub fn get_route(request: &str) -> Option<String> {
    let first_line = request.lines().next()?;
    let parts: Vec<&str> = first_line.split_whitespace().collect();
    if parts.len() > 1 {
        Some(parts[1].to_string())
    } else {
        None
    }
}
//to link route request to route config
pub fn match_route(request: &str, server_config: &Server) -> Result<Route, HttpStatus> {
    let path = get_route(request).ok_or(HttpStatus::BadRequest)?;
    let method = get_http_method(request).ok_or(HttpStatus::BadRequest)?;
    server_config.routes.iter()
        .find(|route| route.route == path && route.methods.contains(&method))
        .cloned()
        .ok_or(HttpStatus::NotFound)
}

