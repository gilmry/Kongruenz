{{/*
Le socle n'accepte que les clés qu'il connaît. Une clé inconnue, à n'importe quel niveau
(securityContext glissé dans les valeurs, surcharge imbriquée venue de la pile ou de `global`),
fait échouer le rendu : on ne desserre pas un garde-fou par une valeur que le gabarit ignorerait
aujourd'hui et lirait demain.
Le verdict sur les garde-fous eux-mêmes est rendu par le contrôle du rendu
(deploiement/tests/verifier_rendu.py), pas ici.
*/}}
{{- define "socle.version" -}}0.1.0{{- end -}}

{{- define "socle.cles" -}}
{{- $valeurs := index . 0 -}}{{- $permises := index . 1 -}}{{- $chemin := index . 2 -}}
{{- if and $valeurs (not (kindIs "map" $valeurs)) -}}
{{- fail (printf "[socle:valeur-inconnue] %s : une table est attendue" $chemin) -}}
{{- end -}}
{{- range $cle, $_ := $valeurs -}}
{{- if not (has $cle $permises) -}}
{{- fail (printf "[socle:valeur-inconnue] %s.%s : clé non permise par le socle" $chemin $cle) -}}
{{- end -}}
{{- end -}}
{{- end -}}

{{- define "socle.valider" -}}
{{- $v := .Values -}}
{{- include "socle.cles" (list $v (list "nom" "image" "port" "repliques" "securite" "ressources" "env" "secrets" "sondes" "global" "socle") "valeurs") -}}
{{- include "socle.cles" (list $v.global (list) "valeurs.global") -}}
{{/* Helm range sous `socle` les valeurs de la dépendance bibliothèque ; elle n'en lit aucune. */}}
{{- include "socle.cles" (list $v.socle (list "global") "valeurs.socle") -}}
{{- if $v.socle }}{{ include "socle.cles" (list $v.socle.global (list) "valeurs.socle.global") }}{{ end -}}
{{- include "socle.cles" (list $v.image (list "depot" "etiquette" "empreinte") "valeurs.image") -}}
{{- include "socle.cles" (list $v.securite (list "utilisateur" "groupe") "valeurs.securite") -}}
{{- include "socle.cles" (list $v.ressources (list "requetes" "limites") "valeurs.ressources") -}}
{{- include "socle.cles" (list $v.sondes (list "sante" "pret") "valeurs.sondes") -}}
{{- if $v.ressources -}}
{{- include "socle.cles" (list $v.ressources.requetes (list "cpu" "memoire") "valeurs.ressources.requetes") -}}
{{- include "socle.cles" (list $v.ressources.limites (list "cpu" "memoire") "valeurs.ressources.limites") -}}
{{- end -}}
{{- range $nom, $ref := $v.secrets -}}
{{- include "socle.cles" (list $ref (list "secret" "cle") (printf "valeurs.secrets.%s" $nom)) -}}
{{- end -}}
{{- range $nom, $valeur := $v.env -}}
{{- if not (kindIs "string" $valeur) -}}
{{- fail (printf "[socle:valeur-inconnue] valeurs.env.%s : une chaîne est attendue" $nom) -}}
{{- end -}}
{{- end -}}
{{- end -}}

{{/* Étiquettes communes ; les politiques réseau de la plomberie sélectionnent sur le nom. */}}
{{- define "socle.etiquettes" -}}
app.kubernetes.io/name: {{ required "[socle:nom] valeurs.nom est obligatoire" .Values.nom }}
app.kubernetes.io/instance: {{ .Release.Name }}
app.kubernetes.io/part-of: kongruenz
app.kubernetes.io/managed-by: {{ .Release.Service }}
{{- end -}}

{{- define "socle.selecteur" -}}
app.kubernetes.io/name: {{ .Values.nom }}
app.kubernetes.io/instance: {{ .Release.Name }}
{{- end -}}

{{/* Marque du gabarit : le contrôle du rendu refuse toute ressource qui ne la porte pas. */}}
{{- define "socle.marque" -}}
kongruenz.coop/gabarit: socle.{{ . }}
kongruenz.coop/socle: {{ include "socle.version" nil }}
{{- end -}}
