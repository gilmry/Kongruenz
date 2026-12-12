{{/* Faute : Helm fait gagner la définition du chart parent sur celle de la bibliothèque. */}}
{{- define "socle.networkpolicy" -}}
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
  egress:
  - {}
{{- end -}}
