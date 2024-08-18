# Fonctionalité crées:
- creation d'un fichier de configuration yaml: voir fichier config.yml
- creation d"un enum pour faciliter la gestion des erreur : voir config.rs
- creation des serveurs en se basant sur le fichier config.yml voir fichier main.rs ligne 29 
- lancement des serveurs: voir fichier  main.rs ligne ligne 57
- interception des requetes de l'utilisateur voir fichier reqsuest.rs fonction handle_request()
- recuperation de l'adresse ip du serveur: voir fichier request.rs ligne 20
- recuperer la configuration du serveur conrespondant à la requete de l'utilisateur: voir fichier request.rs ligne 32
- gestion du cas ou on appelle un serveur qui n'a pas de route configurée: voir  fichier request.rs ligne 45
- gestion des erreur 500 quand on a des erreur coté serveurs: voir  fichier request.rs et response.rs
- gestion des erreur 404 : quand la requete ne correspond pas aux routes configurés
- gestion des erreurs 405 quand la methode n'est pas authorisée fichier 
- affichage de la page par defaut quand la route est un repertoire ou quand aucune route est configurée.
- interdition de configuré un serveur avec des ports identiques.
- réponse pour la gestion des error: voir fichier response.rs fonction send_error_response
- 

# fonctionnalités restantes
- excution fichier .py ou .php
- cookies et sessions
- limitation de la taille des requetes
- upload de fichier
- la redirection
# guidline
- creer des branche pour chaque fonctionnalitées
- Pour chaque fonctionnalité veuillé créer des fichiers apart.
- avant de creer une fonction veuiller verifier s'il y'a pas deja une fonction existant dans resquest.re, response.rs, congig.rs.
- Veuillez bien respecter le format du fichier de configuration
- veuillez créer les fichiers ou repertoires que vous mettez dans le fichier de configuration
- en cas de question contactez moi





