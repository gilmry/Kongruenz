# language: fr
# Documentation vivante (story L.2, ADR-019) : le déploiement consenti, au niveau des cas d'usage.
# Chaque scénario porte au moins une étiquette @test:<fichier>::<fonction> vers le test qui le
# prouve ; le gate `bash harness/run-doc-vivante.sh` le vérifie. Les tests liés jouent les cas
# d'usage sur les adaptateurs en mémoire du noyau ; l'adaptateur HTTP et l'exécutant viennent avec
# les stories L.3 et L.4. Les données sont fictives ; l'acteur n'est désigné que par sa nature.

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
