use std::io::{self, Write};
use std::{fs, net::TcpStream};
use std::path::Path;
use crate::config::{HttpStatus, Server};

pub fn get_matched_path(server_config: &Server, requested_route: &str)-> Result<String, HttpStatus>{
    let route = server_config.routes.iter()
    .find(|route| route.route == requested_route)
    .ok_or(HttpStatus::NotFound);
    match route {
        Ok(route) =>{
            Ok(route.file_response.clone())
        },
        _=>{
            Err(HttpStatus::Ok)
        }
    }
}

pub fn get_file_content(server_config: &Server, requested_route: &str) -> Result<String, HttpStatus> {
    // Trouver la route correspondant à la route demandée
    let route = server_config.routes.iter()
        .find(|route| route.route == requested_route)
        .ok_or(HttpStatus::NotFound)?;

    // Construire le chemin complet du fichier
    let file_path = Path::new(&route.directory).join(&route.file_response);


    // Lire le contenu du fichier
    match fs::read_to_string(&file_path) {
        Ok(content) => Ok(content),
        Err(_) =>{
            eprintln!("Failed to read file at path: {}", file_path.display());
            Err(HttpStatus::InternalServerError)
        },
    }
}

pub fn default_response(stream: &mut TcpStream,file: &str) {
    let file_path = Path::new(file);
    // Lire le contenu du fichier
    match fs::read_to_string(&file_path) {
        Ok(content) =>{
            let response = format!(
                "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\n\r\n{}",
                "201",
                "ok",
                "text/html",
                content.len(),
                content 
            );        
            let _ = stream.write_all(response.as_bytes());
        },
        Err(_) =>{
        },
    }
}
/**
 * envoyer une reponse en cas d'érreur
 * dir: repertoir ou se trouve le fichier, 
    file: le fichier,
    stream: le flux,
    status: HttpStatus,
    content_type: ex text/html, etc
 */
pub fn send_error_response(
    dir: &str, 
    file:&str,
    stream: &mut TcpStream,
    status: HttpStatus,
    content_type: &str){
        let file_path = Path::new(dir).join(file);
    // Lire le contenu du fichier
    match fs::read_to_string(&file_path) {
        Ok(content) =>{
            let response = format!(
                "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\n\r\n{}",
                status.status_code(),
                status.status_message(),
                content_type,
                content.len(),
                content 
            );        
            let _ = stream.write_all(response.as_bytes());
        },
        Err(_) =>{
        },
    }

}

pub fn send_response(
    stream: &mut TcpStream,
    content: &str,
    status: HttpStatus,
    content_type: &str
) -> io::Result<()> {

    let response = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\n\r\n{}",
        status.status_code(),
        status.status_message(),
        content_type,
        content.len(),
        content 
    );

    // Envoyer la réponse au client
    stream.write_all(response.as_bytes())?;
    Ok(())
}
