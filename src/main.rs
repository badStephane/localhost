use std::{collections::HashSet, net::TcpListener, os::fd::AsRawFd, sync::{Arc, Mutex}};
use libc::{epoll_create1, epoll_ctl, epoll_event, epoll_wait, EPOLLIN, EPOLL_CTL_ADD};

use config::get_config;
use request::handle_request;

pub mod config;
pub mod request;
pub mod response;

fn main() {
    // Créer une instance de la configuration protégée par Arc et Mutex
    let config = Arc::new(Mutex::new(get_config()));

    // Déverrouiller le Mutex pour accéder aux champs de Config
    let config = config.lock().unwrap();
    let servers = &config.servers; // Utiliser une référence pour éviter de déplacer la valeur

    let mut available_ports: HashSet<u16> = HashSet::new();
    let mut listeners = Vec::new();
    let mut events = vec![epoll_event { events: 0, u64: 0 }; 10];

    // Création d'une instance epoll pour lire les entrées et sorties des fichiers Unix
    let epoll_fd = unsafe { epoll_create1(0) };
    if epoll_fd < 0 {
        panic!("Failed to create epoll instance");
    }

    // 1. Création d'un listener pour écouter sur le réseau pour chaque serveur (creation des serveurs)
    for server in servers {
        let ports = &server.ports;
        for port in ports {
            let address = format!("{}:{}", server.address, port);
            if !available_ports.insert(*port) {
                eprintln!("The Port {} is already in use", port);
            }
            match TcpListener::bind(&address) {
                Ok(listener) => {
                    listener.set_nonblocking(true).expect("Cannot set non-blocking");
                    let fd = listener.as_raw_fd();
                    let mut event = epoll_event {
                        events: EPOLLIN as u32,
                        u64: fd as u64,
                    };

                    unsafe {
                        epoll_ctl(epoll_fd, EPOLL_CTL_ADD, fd, &mut event);
                    }

                    listeners.push(listener);
                }
                Err(e) => eprintln!("Failed to bind to {}: {}", address, e),
            }
        }
    }

    // 2. Pour écouter les événements du réseau (lancement des serveurs)
    loop {
        let nfds = unsafe { epoll_wait(epoll_fd, events.as_mut_ptr(), events.len() as i32, -1) };
        if nfds < 0 {
            eprintln!("Failed to wait for epoll events");
            continue;
        }

        for i in 0..nfds {
            let event = &events[i as usize];
            let fd = event.u64;

            if let Some(listener) = listeners.iter().find(|l| l.as_raw_fd() as u64 == fd) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let config = config.clone(); 
                        std::thread::spawn(move || {
                            handle_request(stream, config);
                        });
                    }
                    Err(e) => eprintln!("Failed to accept connection: {}", e),
                }
            }
        }
    }
}
