# language: fr
# Documentation vivante (PRD § 9, story T.1) : les cinq flux critiques. Chaque scénario porte au
# moins une étiquette @test:<fichier>::<fonction> vers le test qui le prouve ; le gate
# `bash harness/run-doc-vivante.sh` refuse un scénario sans lien, un lien vers une fonction absente
# et tout jeton, clé ou donnée réelle dans ce fichier. Les tests liés jouent les cas d'usage de bout
# en bout (adaptateurs en mémoire) ; la story 4.5 les rejouera contre le binaire déployé, une fois
# l'adaptateur HTTP livré (story 2.3). Les données sont fictives ; l'acteur n'est désigné que par
# son rôle.

Fonctionnalité: Boucle d'un associé, de la commande à la vue

  @flux-1
  @test:modules/associe/associe-application/tests/flux_critiques.rs::flux_1_proposer_consentir_chaine_intacte_fait_visible
  Scénario: Proposer, consentir, voir la chaîne vérifiée et le fait dans la vue
    Étant donné un associé muni d'un jeton valide de portée associé
    Quand il propose un texte puis qu'un autre associé consent
    Alors chaque commande laisse une entrée d'audit chaînée et signée
    Et le rejeu de la chaîne du flux rend « intacte »
    Et la vue rend un fait d'état « consentie »

  @flux-2
  @test:modules/associe/associe-application/tests/flux_critiques.rs::flux_2_signaler_attendre_decider_escalader
  Scénario: Signaler un conflit, attendre une décision humaine nommée, escalader
    Étant donné une proposition ouverte
    Quand un associé signale un conflit
    Alors la vue rend un fait d'état « conflit_en_attente_de_decision »
    Et aucune escalade n'a lieu sans décision d'un humain nommé
    Quand un associé habilité décide l'escalade
    Alors la vue rend « conflit_escalade » et le fait cite la décision

  @flux-3
  @test:modules/associe/associe-application/tests/flux_critiques.rs::flux_3_retouche_en_base_rompt_la_chaine
  @test:crates/kongruenz-kernel/src/audit.rs::retouche_de_chaque_champ_couvert
  Scénario: Une retouche en base rompt la chaîne
    Étant donné une chaîne d'audit intacte de trois entrées
    Quand une entrée est retouchée directement en base
    Alors le rejeu rend « rompue » avec la version et la raison de la rupture

  @flux-4
  @test:modules/associe/associe-application/tests/flux_critiques.rs::flux_4_jeton_expire_hors_portee_ou_agent_refuse
  @test:crates/kongruenz-kernel/src/habilitation.rs::quatre_refus
  @test:crates/kongruenz-kernel/src/habilitation.rs::agent_et_discordance
  Scénario: Jeton expiré, hors portée ou d'agent : refus
    Étant donné une commande valide
    Quand elle arrive avec un jeton expiré, ou hors portée, ou porté par un agent
    Alors elle est refusée avec un code de refus, sans écho de la charge
    Et aucune entrée d'audit n'est écrite

  @flux-5
  @test:modules/associe/associe-application/tests/flux_critiques.rs::flux_5_doublon_un_seul_effet
  Scénario: Un doublon ne produit qu'un seul effet
    Étant donné une commande déjà traitée
    Quand le même message revient, en double ou en retard
    Alors l'accusé signale le doublon
    Et la chaîne ne compte qu'une seule entrée pour ce message
