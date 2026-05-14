# Rôle Ansible `hardening` — durcissement ISO 27001 équivalent

Rôle consolidé (vs KoproGo qui le sépare en `security` + `hardening` se
chevauchant — anti-pattern documenté dans la mémoire projet).

## Périmètre couvert

| Composant | Source | Rôle |
|---|---|---|
| **fail2ban** | apt | Bannissement IPs malveillantes (SSH, Traefik, API, PG) |
| **CrowdSec** | repo officiel | WAF communautaire + bouncer iptables |
| **Suricata** | PPA `oisf/suricata-stable` | IDS réseau, règles locales |
| **rkhunter** | apt | Détection rootkits, cron daily 04:00 |
| **Lynis** | apt | Audit système, cron weekly Sunday 03:00 |
| **AIDE** | apt | Intégrité fichiers, cron daily 03:30 |
| **auditd** | apt | Audit kernel, `audit-rules.d/99-kongruenz.rules` |
| **SSH** | sshd_config | Hardening (PermitRootLogin no, PasswordAuth no, AllowUsers) |
| **sysctl** | conf.d | `99-kongruenz-hardening.conf` + apply |
| **unattended-upgrades** | apt | Security updates auto |
| **LUKS** | cryptsetup | Optionnel (`luks_enabled: true`), clés hors-bande |

## Variables clés

| Variable | Default | Description |
|---|---|---|
| `hardening_user` | `kongruenz` | User principal applicatif |
| `fail2ban_bantime` | `3600` | Durée du ban en secondes |
| `fail2ban_findtime` | `600` | Fenêtre de détection |
| `fail2ban_maxretry` | `5` | Nb tentatives avant ban |
| `crowdsec_enabled` | `true` | Active CrowdSec + bouncer |
| `suricata_enabled` | `true` | Active Suricata IDS |
| `luks_enabled` | `false` | Active LUKS sur volume data |
| `ssh_allowed_users` | `[kongruenz]` | Liste blanche SSH |
| `ssh_port` | `22` | Port SSH (changer recommandé) |

## Idempotence

Tous les modules Ansible utilisés sont idempotents (`apt`, `template`,
`systemd`, `lineinfile`, `cron`). Aucun `command:` ou `shell:` sauf pour la
validation post-déploiement.

## Tests

À ajouter : `molecule` test avec Docker.

## TODO

- [ ] Templates Jinja2 dans `templates/` (sshd_config, sysctl, audit-rules, suricata-local, fail2ban filters)
- [ ] Handlers dans `handlers/main.yml` (restart sshd, restart fail2ban, reload sysctl, restart auditd)
- [ ] Defaults dans `defaults/main.yml`
- [ ] Inclure dans le playbook env : `monosite/vps/dev/ansible/playbook.yml`

Référence : KoproGo `infrastructure/_shared/ansible/roles/hardening/`.
