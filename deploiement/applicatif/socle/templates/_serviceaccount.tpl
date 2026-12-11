{{/* socle.serviceaccount : un compte par OS, sans jeton monté (architecture § 5). */}}
{{- define "socle.serviceaccount" -}}
{{- include "socle.valider" . -}}
apiVersion: v1
kind: ServiceAccount
metadata:
  name: {{ .Values.nom }}
  labels:
    {{- include "socle.etiquettes" . | nindent 4 }}
  annotations:
    {{- include "socle.marque" "serviceaccount" | nindent 4 }}
automountServiceAccountToken: false
{{- end -}}
