# language: fr
# Documentation vivante de l'OS d'entité (PRD § 9 de docs/conception/os-entite/02-prd.md, ADR-022).
# Flux 1 (story E1.1) : constituer. Flux 2, 3, 4 et 6 (stories E3.1 et E3.2) : décider. Chaque scénario porte au moins une étiquette
# @test:<fichier>::<fonction> vers le test qui le prouve (gate `bash harness/run-doc-vivante.sh`).
# Les données sont fictives ; l'acteur n'est désigné que par son rôle. Aucune règle de droit n'est
# jugée : la structure est nommée, sa validité ne l'est pas.

Fonctionnalité: Une entité fictive, constituée par le consentement de ses fondateurs

  @flux-1
  @test:modules/entite/entite-application/tests/constitution.rs::flux_1_constituer_une_entite_a_deux_fondateurs
  @test:modules/entite/entite-http/tests/route.rs::flux_1_constituer_une_entite_par_la_route
  Scénario: Proposer, consentir à deux, voir l'entité constituée et sa chaîne vérifiée
    Étant donné une personne munie de la portée de constitution
    Quand elle propose une entité de forme « Belgique / ASBL » en citant deux fondateurs, dont un administrateur initial
    Et que chacun des deux fondateurs consent
    Alors l'entité est constituée au dernier consentement
    Et elle porte une assemblée générale, un organe d'administration et l'organe désigné
    Et elle porte une qualité de membre par fondateur et le mandat de l'administrateur initial
    Et le flux de l'entité compte trois entrées chaînées et signées, dont le rejeu rend « intacte »

  @flux-1
  @test:modules/entite/entite-application/tests/constitution.rs::sans_le_second_consentement_l_entite_reste_en_constitution
  Scénario: Sans le consentement de tous les fondateurs, rien ne s'ouvre
    Étant donné une constitution qui cite deux fondateurs
    Quand un seul consent
    Alors l'entité reste en constitution, sans qualité de membre ni mandat

  @flux-1
  @test:modules/entite/entite-application/tests/constitution.rs::r9_consentement_d_une_personne_non_citee_refuse
  @test:modules/entite/entite-application/tests/constitution.rs::sec_014_agent_et_service_refuses_sur_les_deux_commandes
  Scénario: Seule une personne citée comme fondateur consent
    Étant donné une constitution proposée
    Quand une personne non citée, un agent ou un service tente de consentir
    Alors la commande est refusée et rien n'est écrit

  @flux-1
  @test:modules/associe/associe-application/tests/entite.rs::faits_de_l_entite_ignores_par_la_vue_de_l_associe
  @test:modules/associe/associe-application/tests/entite.rs::chaine_d_entite_rompue_sans_effet_sur_l_etat_de_l_associe
  Scénario: La vue de l'associé ne change pas
    Étant donné des faits d'entité au même magasin d'audit
    Quand un associé lit la vue des faits
    Alors aucun fait d'entité n'y paraît ni n'est compté comme refusé
    Et l'état des chaînes ne dit que celui des flux de l'associé

  @flux-2
  @test:modules/entite/entite-application/tests/constat.rs::flux_2_decision_complete_close_adoptee
  @test:modules/entite/entite-http/tests/route.rs::flux_2_constater_par_la_route
  Scénario: Proposer, voter à deux, constater le résultat
    Étant donné une entité constituée, dont deux personnes ont voix dans l'organe d'administration
    Quand l'une propose une décision et que chacune vote pour
    Et que l'une constate, sous son titre, que la décision est adoptée
    Alors la décision est close, avec son résultat, le titre de qui l'a constaté et ses deux voix
    Et la chaîne de l'entité se rejoue « intacte »

  @flux-2
  @test:modules/entite/entite-application/tests/constat.rs::fr_e13_le_silence_ne_tranche_rien
  @test:modules/entite/entite-application/tests/constat.rs::aucun_fait_de_resultat_sans_constat_humain
  Scénario: Sans constat d'une personne, rien n'est tranché
    Étant donné une décision que toutes les voix soutiennent
    Quand personne n'en constate le résultat
    Alors elle reste proposée, quels que soient le temps passé et les autres commandes
    Et aucun fait de résultat n'existe

  @flux-2
  @test:modules/entite/entite-application/tests/constat.rs::i11_correction_par_une_nouvelle_decision
  Scénario: Corriger une décision close
    Étant donné une décision close
    Quand une nouvelle décision la corrige, puis est close à son tour
    Alors la première se relit inchangée

  @flux-3
  @test:modules/entite/entite-application/tests/constat.rs::flux_3_sec_014_agent_et_service_refuses_sur_les_trois_actes
  Scénario: Ni un agent ni un service ne décide
    Étant donné un agent et un service munis des portées de la décision
    Quand ils tentent de proposer, de voter ou de constater
    Alors chaque commande est refusée et rien n'est écrit

  @flux-4
  @test:modules/entite/entite-application/tests/constat.rs::flux_4_sec_016_ni_voix_ni_second_constat_apres_la_cloture
  Scénario: Après la clôture, plus aucune voix ni second constat
    Étant donné une décision close
    Quand une voix ou un second constat arrive, même identique au premier
    Alors il est refusé, rien n'est écrit et le résultat ne change pas

  @flux-4
  @test:modules/entite/entite-application/tests/decision.rs::sec_015_sans_titre_valable_ni_proposition_ni_voix
  @test:modules/entite/entite-application/tests/constat.rs::sec_015_constater_sans_titre_que_la_decision_existe_ou_non
  Scénario: Sans titre dans l'organe, ni voix ni constat
    Étant donné une décision soumise à un organe
    Quand une personne vote ou constate sans titre dans cet organe, ou sous le titre d'une autre
    Alors la commande est refusée, sans dire si la décision existe ou si elle est close

  @flux-4
  @test:modules/entite/entite-application/tests/decision.rs::i10_meme_voix_sous_un_autre_message_sans_effet
  @test:modules/entite/entite-application/tests/decision.rs::sec_016_seconde_voix_differente_refusee
  Scénario: Une voix en double ne compte qu'une fois
    Étant donné une voix déjà exprimée sur une décision proposée
    Quand la même personne renvoie la même valeur
    Alors rien n'est ajouté
    Mais une valeur différente est refusée

  @flux-6
  @test:modules/entite/entite-application/tests/constat.rs::flux_6_partage_clos_sans_suite
  @test:modules/entite/entite-application/tests/constat.rs::fr_e13_resultat_accepte_quelles_que_soient_les_voix
  Scénario: Un partage, une voix contre une
    Étant donné une décision qui a reçu une voix pour et une voix contre
    Quand un titulaire constate « sans suite »
    Alors la décision est close sur ce résultat, sans qu'aucune règle ait tranché
