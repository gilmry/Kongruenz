---
livrable: validation
projet: Kongruenz, première tranche verticale (kit coopératif de Foyer)
persona: 05-validateur (BMAD, TOGAF phase F)
version: 0.2
date: 2026-12-11
redige_par: agent (rôle conception-bmad, persona 05-validateur)
entree: 01-product-brief v0.1, 02-prd v0.1, 03-architecture v0.1 (+ 03b, openapi.yaml, ADR-011 à 016), 04-epics-stories v0.1, tous signés par le PO
signature_humaine:
  nom: —
  role: PO
  date: —
statut: NON VALIDÉ, verdict PASS en v0.2, en attente de signature du PO (le passage au pilotage est une décision engageante)
---

# Rapport de validation croisée : Kongruenz, première tranche

## Revalidation v0.2 (2026-12-11) : **PASS**

**Fidelity score : 100/100.** Capacités → FR 6/6 (25) ; FR → architecture 17/17 (25) ; FR → stories 17/17 (25) ; classes 4×N dans les stories 112/112, 28 stories (25).

| # | Correction vérifiée | Où |
|---|---|---|
| I-1 | L'abonné refuse un fait sans entrée d'audit, non signé ou de signature invalide ; seul le magasin d'audit construit un `FaitAudite` | PRD FR-002 ; architecture § 2 ; stories 1.5 et 3.1 `@security` ; SEC-012 |
| I-2 | Décision du PO : port `Revocations`, déconnexion back-channel de Keycloak sur `POST /v1/revocations`, refus `jeton_revoque` ; mécanisme `[à confirmer]` avec arrêt prévu s'il diffère | PRD FR-006 ; architecture § 2, § 8 ; ADR-012 amendé ; contrat 0.2.0 ; story 1.10 ; SEC-013 |
| I-3 | Escalade rattachée à ADCON `[hypothèse à valider en phase B]` | PRD, table des types |
| I-4 | Table glossaire → code | architecture § 8bis |
| I-5 | Latence et mémoire mesurées et consignées (mesure, pas gate) | story 4.5 |
| I-6 | Quatre classes dans 3.2, T.1, T.2, T.3 | stories |
| I-7 | Jetons d'accès de 5 minutes `[hypothèse à valider]` | ADR-012 amendé, story 4.3 |

Aucune incohérence nouvelle. Le contrat change de version (0.1.0 → 0.2.0) avant tout code : pas une rupture. Le rapport v0.1 ci-dessous reste comme trace.

---

## Rapport v0.1 (2026-12-11) : CONCERNS

## Statut global : **CONCERNS**

**Fidelity score : 97/100.** Le score dépasse 80, mais trois trous touchent directement un critère de la définition du fini de la lettre (DoD 2) ou une règle des stories (« un type, un vocabulaire »). Le verdict n'est donc pas PASS : on reboucle, brièvement, vers l'architecte, le PM et le Scrum Master (§ 10).

Calcul :

| Composante | Mesure | Points |
|---|---|---|
| Capacités du Brief → FR | 6/6 (§ 7.1 à 7.6 du Brief, toutes citées par au moins un FR) | 25 |
| FR → couches d'architecture | 17/17 | 25 |
| FR → stories | 17/17 | 25 |
| Classes 4×N dans les stories | 95/108 : la story 3.2 n'a pas de `@negative` ; T.1, T.2, T.3 n'ont aucune classe | 22 |
| **Total** | | **97** |

## 1. Cohérence DDD
- Glossaire cohérent Brief → PRD → Archi : ☑ (provisoire, à valider en phase B, marqué partout)
- Bounded contexts stables : ☑ (noyau, rôle d'associé ; vue et terrain hors domaine)
- Invariants présents et codables : ☑, **sauf** le vocabulaire de `DeciderEscalade` / `EscaladeDecidee` (§ 10, I-3)

## 2. Couverture SOLID
☑ Ports par responsabilité (`Signataire`, `MagasinAudit`, `Habilitations`, `VerificateurJeton`…), dépendances vers l'intérieur, domaine sans infrastructure vérifié par `cargo deny`.

## 3. Traçabilité
- Brief → PRD : ☑
- PRD → Architecture : ☑
- PRD → Stories : ☑ ; NFR latence et mémoire sans story qui les mesure (§ 10, I-5)

## 4. Architecture hexagonale
- Backend : ☑ ; l'emplacement de l'adaptateur actix-web reste « à trancher en story » (2.3), acceptable.
- Frontend : sans objet (api-first).

## 5. Glossaire → code : ☐
L'architecture nomme les types (§ 1) mais n'a pas la table « Glossaire DDD → mapping code » du gabarit (§ 10, I-4).

## 6. BDD + documentation vivante : ☑
Cinq flux critiques (PRD § 9), rejoués dans le cluster (4.5) et rendus lisibles (T.1).

## 7. TDD : ☑
Stratégie par couche, propriétés, mutants déclarés.

## 7bis. Classes 4×N
- Matrice 4×N par FR dans le PRD : ☑ (17 × 4)
- 4 classes dans chaque story : ☐ (3.2, T.1, T.2, T.3)
- Aucune FR orpheline d'une classe : ☑

## Contrat API matérialisé : ☑
Fichier écrit avant le code, `deny_unknown_fields`, double validation schéma/serde, tests de contrat contre le binaire, au Sprint 0 (0.2). Client généré sans objet.

## Données et flux : ☑
Stockées, internes, externes ; flux externes limités au montage, avec un point « à lister ».

## 8. Readiness organisationnelle
Scrum à deux : ☑ · Nexus, SAFe : sans objet · ITIL : runbook de reconstruction (4.6) ; le reste hors tranche, assumé.

## 9. « Agent IA Ready »
- Specs assez précises : ☑, sauf I-1 à I-3 qui obligeraient un agent à deviner.
- Critères testables : ☑
- Points irréversibles marqués : ☑ (ADR-011, 014, 015 ; rupture du contrat ; nouvelle brique si 4.1 échoue ; vraies clés age hors tranche)

## 10. Incohérences détectées

| # | Incohérence | Gravité | Renvoyée à |
|---|---|---|---|
| I-1 | **DoD 2, « un événement non signé est refusé »** : rien ne dit qui refuse un événement non signé à la réception. L'architecture garantit qu'on n'*écrit* pas sans signature (1.3), mais aucun abonné (projection) ne vérifie la signature du fait reçu, et aucune story ne teste ce refus. | **bloquante** | architecte (l'abonné vérifie via `Signataire::verifier`, ou le bus ne transporte que des entrées d'audit signées) ; Scrum Master (`@security` de 1.5 et 3.1) |
| I-2 | **Révocation de jeton** : le PRD (FR-006 `@security`) et SEC-001 demandent de refuser un `jti` révoqué ; ni port, ni mécanisme, ni story ne le portent. | moyenne | architecte (soit retirer l'exigence : la durée courte suffit à la tranche ; soit un port `Revocations` alimenté par un événement Keycloak) ; PM ; Scrum Master |
| I-3 | **Vocabulaire de l'escalade** : la story 1.2 exige « un type, exactement un vocabulaire », mais le PRD rattache `DeciderEscalade` / `EscaladeDecidee` à un « passage OPCON → ADCON », sans vocabulaire. | moyenne | PM (rattachement proposé : commande ADCON, puisque la décision ouvre la chaîne administrative, `[hypothèse à valider en phase B]`) |
| I-4 | Table « glossaire → code » absente de l'architecture. | faible | architecte |
| I-5 | NFR latence (500 ms) et mémoire (≤ 10 Go) sans story qui les mesure. | faible | Scrum Master (critère ajouté à 4.5 : mesure consignée, pas un gate) |
| I-6 | Story 3.2 sans `@negative` ; T.1 à T.3 sans classes. | faible | Scrum Master (classes adaptées : par exemple T.3 `@security` = l'agent de recherche n'a aucun droit d'écriture, vérifié par sa configuration ; T.3 `@negative` = une règle sans source est rejetée) |
| I-7 | Durée de vie des jetons (« courts ») sans valeur. | faible | architecte (`[hypothèse à valider : 5 minutes]` dans la configuration du royaume, 4.3) |

## 11. Recommandations

1. Reboucler sur I-1 à I-7 : versions 0.2 du PRD, de l'architecture et des stories, chaque changement daté dans le document, puis nouvelle signature du PO et revalidation. Charge estimée : quelques tours, aucune décision irréversible nouvelle.
2. I-2 contient un choix (retirer l'exigence ou ajouter un port) : il revient au PO.
3. Après PASS : pilotage (A bis), avec conversion des jours-horloge et cycles en tours d'agent pour confronter le Brief § 18.

---
**CONCERNS** : rebouclage vers l'architecte, le PM et le Scrum Master. Le passage au pilotage attend le PASS.
