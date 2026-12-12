{{/* socle.service : ClusterIP seulement ; l'exposition au poste se fait par la plomberie. */}}
{{- define "socle.service" -}}
{{- include "socle.valider" . -}}
apiVersion: v1
kind: Service
metadata:
  name: {{ .Values.nom }}
  labels:
    {{- include "socle.etiquettes" . | nindent 4 }}
  annotations:
    {{- include "socle.marque" "service" | nindent 4 }}
spec:
  type: ClusterIP
  selector:
    {{- include "socle.selecteur" . | nindent 4 }}
  ports:
  - name: http
    port: {{ .Values.port }}
    targetPort: http
    protocol: TCP
{{- end -}}
