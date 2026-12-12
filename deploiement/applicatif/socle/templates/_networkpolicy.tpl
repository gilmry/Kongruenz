{{/*
socle.networkpolicy : l'OS arrive isolé, entrée et sortie, même dans un espace de noms qui
n'aurait pas reçu la plomberie. Il n'ouvre rien lui-même : chaque ouverture est une politique
nommée de la plomberie (deploiement/plomberie/flux.yaml). Les politiques s'additionnent, celle-ci
ne retire donc rien à une ouverture déclarée.
*/}}
{{- define "socle.networkpolicy" -}}
{{- include "socle.valider" . -}}
apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata:
  name: {{ .Values.nom }}-isole
  labels:
    {{- include "socle.etiquettes" . | nindent 4 }}
  annotations:
    {{- include "socle.marque" "networkpolicy" | nindent 4 }}
spec:
  podSelector:
    matchLabels:
      {{- include "socle.selecteur" . | nindent 6 }}
  policyTypes:
  - Ingress
  - Egress
{{- end -}}
