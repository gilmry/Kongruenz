# Access Control Policy — Kongruenz (clauses A.8.2 / A.8.3 / A.8.5)

## Statut : Draft

## 1. Rôles applicatifs (RBAC)

| Rôle | Périmètre | Accès en écriture |
|---|---|---|
| SuperAdmin | Plateforme entière (multi-tenant) | Tout |
| Syndic | Sa copropriété uniquement | Buildings, Owners, Meetings, Resolutions, Expenses |
| Owner | Son unité uniquement | Vote (limité), preferences, GDPR endpoints |
| Accountant | Sa copropriété | Journal entries, charge distribution |
| Contractor | Tickets/quotes assignés | Statut quote, report |
| BoardMember | Sa copropriété (lecture étendue) | Board decisions, comments |

## 2. Accès infrastructure

| Système | Mécanisme | MFA |
|---|---|---|
| SSH serveurs | clé ED25519 + bastion | obligatoire |
| ArgoCD | OIDC (GitHub) | obligatoire |
| Vault | OIDC + AppRole pour services | obligatoire (humain) |
| GitHub repo | OIDC + WebAuthn | obligatoire |
| AWS/OVH console | OIDC + WebAuthn | obligatoire |

## 3. Politique de mots de passe

Conforme NIST 800-63B :
- Longueur minimale : 12 caractères
- Pas de rotation forcée
- Vérification contre listes (haveibeenpwned)
- TOTP obligatoire pour tous les rôles élevés

## 4. Révocation

Procédure : ticket Helpdesk → désactivation < 1 h ouvré → revue trimestrielle des
comptes inactifs > 90 j.

TODO : compléter le RACI exact pour chaque processus.
