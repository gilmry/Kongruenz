# GDPR Compliance — Kongruenz (clause A.18.1)

## Statut : Draft

## 1. Bases légales

| Traitement | Base légale | Art. RGPD |
|---|---|---|
| Gestion copropriété (Koprogo) | Exécution d'un contrat (mandat syndic) | 6.1.b |
| Comptabilité (Banko) | Obligation légale (PCMN, conservation 7 ans) | 6.1.c |
| Inscription école (Gestudio) | Exécution d'un contrat | 6.1.b |
| Newsletters | Consentement | 6.1.a |
| Logs sécurité | Intérêt légitime | 6.1.f |

## 2. Endpoints obligatoires

| Endpoint | Article | Description |
|---|---|---|
| `GET /api/v1/gdpr/export` | 15, 20 | Droit d'accès + portabilité (JSON + CSV) |
| `PUT /api/v1/gdpr/rectify` | 16 | Droit de rectification |
| `DELETE /api/v1/gdpr/erase` | 17 | Droit à l'effacement (avec hold légal compta 7 ans) |
| `POST /api/v1/gdpr/restrict-processing` | 18 | Limitation du traitement |
| `POST /api/v1/gdpr/object` | 21 | Droit d'opposition |
| `POST /api/v1/gdpr/marketing-preference` | 7 | Retrait de consentement marketing |

## 3. Mesures techniques

- **Chiffrement at-rest** : LUKS AES-XTS-512 (disques serveurs), TDE-équivalent PG.
- **Chiffrement in-transit** : TLS 1.3 obligatoire, HSTS, certificate pinning mobile.
- **Pseudonymisation** : ids UUID v7 (pas d'auto-incrément), pas de PII dans les logs.
- **Audit trail** : `audit_logs` table par bounded context, append-only.
- **Retention** : configurable par type de donnée, soft-delete avec purge programmée.
- **DPIA** : à conduire pour chaque module (Koprogo : ✗ TODO, Banko : ✗ TODO).

## 4. Sous-traitants

| Sous-traitant | Service | DPA |
|---|---|---|
| OVHcloud | Hébergement | ✓ (DPA standard) |
| GitHub | Code repository | ✓ |
| (à venir) | Email transactionnel | TODO |
| (à venir) | Paiement Stripe / Mollie | TODO |

## 5. Notification de violation

Sous **72 heures** à l'APD belge (et à la CNIL si concerne des utilisateurs FR).
Template : `docs/post-mortems/template-data-breach.md` (à créer).

TODO : finaliser la DPIA pour Koprogo dès le Jalon 1.
