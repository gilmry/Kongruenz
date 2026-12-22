# language: fr
# Documentation vivante de l'OS d'entité (PRD § 9 de docs/conception/os-entite/02-prd.md, ADR-022).
# Flux 1 (story E1.1) : constituer. Chaque scénario porte au moins une étiquette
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
