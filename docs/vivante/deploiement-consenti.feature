# language: fr
# Documentation vivante (story L.2, ADR-019) : le déploiement consenti, au niveau des cas d'usage.
# Chaque scénario porte au moins une étiquette @test:<fichier>::<fonction> vers le test qui le
# prouve ; le gate `bash harness/run-doc-vivante.sh` le vérifie. Les tests liés jouent les cas
# d'usage sur les adaptateurs en mémoire du noyau ; depuis la story L.3, les trois derniers
# scénarios passent par la route des commandes du contrat (`POST /v1/commandes`), comme le binaire
# la sert (le gate `services` rejoue le circuit contre PostgreSQL, OpenBao et Keycloak).
# L'exécutant vient avec la story L.4. Les données sont fictives ; l'acteur n'est désigné que par
# sa nature.

Fonctionnalité: Un agent propose un déploiement, un humain nommé consent, l'exécutant rend compte

  @test:modules/deploiement/deploiement-application/tests/deploiement.rs::demande_d_agent_autorisee_par_une_personne_puis_appliquee
  Scénario: Demande d'un agent, autorisation d'une personne, application constatée
    Étant donné un agent muni de la portée de demande
    Quand il demande le déploiement d'une révision complète sur un environnement et un substrat
    Alors la demande reste « demandée » : c'est une proposition
    Quand une personne munie de la portée de cet environnement autorise la même cible
    Et que l'exécutant, par son jeton machine, constate l'application
    Alors le flux de la demande compte trois entrées et son rejeu rend « intacte »

  @test:modules/deploiement/deploiement-application/tests/deploiement.rs::agent_qui_autorise_refuse_par_le_noyau
  Scénario: Un agent n'autorise jamais
    Étant donné une demande ouverte
    Quand un agent, même muni de la portée d'autorisation, tente d'autoriser
    Alors la commande est refusée et rien n'est écrit

  @test:modules/deploiement/deploiement-application/tests/deploiement.rs::autorisation_d_une_cible_differente_refusee
  @test:modules/deploiement/deploiement-application/tests/deploiement.rs::portee_d_un_autre_environnement_refusee
  Scénario: Le consentement porte sur la cible exacte de la demande
    Étant donné une demande pour l'environnement de production
    Quand une personne autorise une autre application, révision, environnement ou substrat
    Et qu'une autre n'a que la portée d'un autre environnement
    Alors l'autorisation est refusée et rien n'est écrit

  @test:modules/deploiement/deploiement-application/tests/deploiement.rs::meme_personne_qui_demande_et_autorise_refusee
  Scénario: Celui qui demande n'autorise pas lui-même
    Étant donné une demande déposée par une personne
    Quand cette même personne tente de l'autoriser
    Alors l'autorisation est refusée
    Et une autre personne habilitée peut l'autoriser

  @test:modules/deploiement/deploiement-application/tests/deploiement.rs::constat_avant_autorisation_refuse
  @test:modules/deploiement/deploiement-application/tests/deploiement.rs::double_constat_refuse
  Scénario: L'exécutant ne rend compte qu'une fois, après l'autorisation
    Étant donné une demande qui n'est pas autorisée, ou dont l'issue est déjà constatée
    Quand l'exécutant constate une application ou un échec
    Alors le constat est refusé et rien n'est écrit

  @test:modules/deploiement/deploiement-http/tests/route.rs::commande_de_deploiement_aiguillee_vers_le_deploiement
  @test:modules/deploiement/deploiement-http/tests/route.rs::commande_de_l_associe_reste_a_l_associe
  Scénario: Une seule route des commandes, deux modules qui ne se croisent pas
    Étant donné l'OS d'associé et le déploiement servis par la même route des commandes
    Quand un agent dépose une demande de déploiement
    Alors elle est traitée par le déploiement et rien n'est écrit au journal de l'associé
    Quand une personne dépose une proposition de l'associé
    Alors elle est traitée par l'associé et rien n'est écrit au flux d'une demande

  @test:modules/deploiement/deploiement-http/tests/route.rs::agent_qui_autorise_refuse_par_la_route
  Scénario: Par la route, un agent n'autorise jamais
    Étant donné une demande déposée par un agent
    Quand cet agent, muni de la portée d'autorisation de l'environnement, autorise par la route
    Alors la route répond « acteur non humain », sans écho, et la demande reste une proposition

  @test:modules/deploiement/deploiement-http/tests/route.rs::chaine_de_la_demande_verifiee_par_la_route
  Scénario: La chaîne d'une demande se vérifie par la route
    Étant donné une demande d'agent, autorisée par une personne, dont l'exécutant constate l'application
    Quand on demande la vérification du flux de la demande par la route d'audit
    Alors la chaîne est intacte, compte trois entrées et finit sur le hachage du dernier accusé
