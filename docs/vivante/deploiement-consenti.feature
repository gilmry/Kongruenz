# language: fr
# Documentation vivante (story L.2, ADR-019) : le déploiement consenti, au niveau des cas d'usage.
# Chaque scénario porte au moins une étiquette @test:<fichier>::<fonction> vers le test qui le
# prouve ; le gate `bash harness/run-doc-vivante.sh` le vérifie. Les tests liés jouent les cas
# d'usage sur les adaptateurs en mémoire du noyau ; depuis la story L.3, les trois derniers
# scénarios passent par la route des commandes du contrat (`POST /v1/commandes`), comme le binaire
# la sert (le gate `services` rejoue le circuit contre PostgreSQL, OpenBao et Keycloak). Depuis la
# story L.3b (contrat 0.4.0), la vue d'une demande se lit par `GET /v1/deploiements/{demande_id}`
# et chaque refus du déploiement rend son propre code. L'exécutant vient avec la story L.4. Les
# données sont fictives ; l'acteur n'est désigné que par sa nature.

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

  @test:modules/deploiement/deploiement-http/tests/lecture.rs::demande_autorisee_lue_par_la_route_avec_sa_cible_exacte
  @test:apps/kongruenz-monolith/tests/services.rs::deploiement_branche_sur_les_services
  Scénario: L'exécutant lit la cible autorisée dans le fait signé
    Étant donné une demande d'agent autorisée par une personne
    Quand l'exécutant lit la demande par la route de lecture des déploiements
    Alors il lit l'état « autorisée » et la cible du fait d'autorisation
    Et la version et le hachage de ce fait, ceux de l'accusé de l'autorisation et du dernier maillon de la chaîne vérifiée
    Et la réponse ne laisse voir ni acteur ni identifiant de jeton

  @test:modules/deploiement/deploiement-http/tests/lecture.rs::la_vue_sert_la_cible_signee_de_l_autorisation
  Scénario: La cible servie est celle de l'autorisation, jamais celle de la demande
    Étant donné une autorisation signée et chaînée pour une autre cible que la demande
    Quand la vue est reconstruite puis lue
    Alors elle sert la cible signée de l'autorisation, à côté de la cible demandée

  @test:modules/deploiement/deploiement-http/tests/lecture.rs::etat_de_la_demande_avant_et_apres_le_constat
  Scénario: L'état d'une demande suit ses faits
    Étant donné une demande d'agent
    Alors elle se lit « demandée », sans autorisation
    Quand une personne l'autorise et que l'exécutant constate l'application
    Alors elle se lit « appliquée » et son autorisation reste celle du fait d'autorisation
    Et une demande dont l'échec est constaté se lit « échouée »

  @test:modules/deploiement/deploiement-http/tests/lecture.rs::demande_inconnue_et_lecture_sans_jeton_refusees
  Scénario: Une demande inconnue ne se lit pas, ni sans jeton
    Quand on lit une demande inconnue ou un identifiant hors forme
    Alors la route répond « objet inconnu »
    Et sans jeton ou avec un jeton inconnu, elle refuse avant de lire la vue

  @test:modules/deploiement/deploiement-http/tests/lecture.rs::rejeu_du_demarrage_reconstruit_la_vue
  @test:apps/kongruenz-monolith/tests/services.rs::deploiement_branche_sur_les_services
  Scénario: La vue des demandes se reconstruit au démarrage
    Étant donné des demandes demandées, autorisées et appliquées
    Quand le binaire redémarre sur le même magasin d'audit
    Alors chaque demande se lit exactement comme avant

  @test:modules/deploiement/deploiement-http/tests/route.rs::meme_demandeur_refuse_par_la_route_avec_son_code
  @test:modules/deploiement/deploiement-http/tests/route.rs::cible_differente_refusee_par_la_route_avec_son_code
  @test:modules/deploiement/deploiement-http/tests/route.rs::constat_avant_autorisation_et_service_qui_demande_ont_leur_code
  Scénario: Chaque refus du déploiement rend son propre code
    Quand la personne qui a demandé autorise elle-même
    Alors la route répond « même demandeur »
    Quand une personne autorise une autre cible
    Alors la route répond « cible différente »
    Quand l'exécutant constate avant l'autorisation, ou qu'un service demande
    Alors la route répond « non autorisée », ou « nature non admise »
    Et rien n'est écrit

  @test:modules/deploiement/deploiement-http/tests/lecture.rs::vue_de_l_associe_non_affectee_par_le_deploiement
  Scénario: La vue de l'associé ne compte pas les faits du déploiement
    Étant donné des faits de déploiement dans le magasin d'audit commun
    Quand la vue de l'associé est reconstruite
    Alors elle n'en refuse ni n'en sert aucun
    Quand la chaîne d'une demande est rompue
    Alors l'état des chaînes de l'associé reste intact et la vue de la demande se lit « rompue »

  @test:modules/deploiement/deploiement-http/tests/lecture.rs::la_vue_refuse_une_autorisation_non_verifiee_ou_mal_chainee
  Scénario: La vue ne sert une autorisation qu'après en avoir vérifié la signature et le chaînage
    Étant donné une autorisation signée d'une clé inconnue, et une autre mal chaînée
    Quand la vue est reconstruite
    Alors les deux sont refusées et comptées
    Et chaque demande se lit « demandée », sans autorisation, sa chaîne « rompue »
