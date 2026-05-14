# ISMS Scope — Kongruenz (clause 4.3 ISO/IEC 27001:2022)

## Statut : Draft

## 1. Périmètre couvert

Le SMSI Kongruenz couvre :

- L'écosystème logiciel **Kongruenz** (monorepo Rust, modules Koprogo, Banko, Gestudio, Taginy, Digital-flows).
- L'infrastructure d'hébergement **OVH** (Gravelines, Roubaix, Strasbourg — UE).
- Les services SaaS publics délivrés à partir de cet hébergement.
- Les processus de développement, build, déploiement (CI/CD GitHub).
- Les processus d'exploitation (monitoring, backups, incident response).
- Les données traitées : copropriétaires, syndics, écoles ASBL, comptabilité belge.

## 2. Exclusions

Sont **hors périmètre** :

- La sécurité physique des datacenters OVH (couvert par OVH ISO 27001).
- Les endpoints des utilisateurs finaux (postes de travail, mobiles personnels).
- Les services tiers consommés (Stripe, e-ID, itsme, OVH Cloud) au-delà de la frontière API.

## 3. Localisation des données

- **Hébergement** : Union européenne (OVH France).
- **Sauvegardes** : Union européenne (S3 OVH).
- **Aucun transfert hors UE** sans clause contractuelle type (SCC) explicite.

## 4. Parties intéressées

| Partie | Attente |
|---|---|
| Copropriétaires belges (utilisateurs Koprogo) | Confidentialité, intégrité, disponibilité, conformité RGPD |
| Syndics professionnels | Audit trail, RBAC, traçabilité |
| Régulateur (APD/CNIL) | Conformité RGPD, DPIA documentée |
| Contributeurs open source | Transparence, AGPL-3.0 respecté |
| Hébergeur OVH | Respect des CGU, pas d'usage abusif |

## 5. Référence Méthode Maury

Manifeste : <https://github.com/gilmry/manifest>.
TODO : compléter avec les références spécifiques au métier de chaque module
(Koprogo : Art. 3.84+ CC belge ; Banko : PCMN ; Gestudio : législation ASBL).
