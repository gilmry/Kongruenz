{{/*
socle.deployment : le seul chemin vers un Deployment. Garde-fous écrits en dur (architecture § 5) :
non racine, système de fichiers en lecture seule, pas d'escalade, aucune capacité, seccomp
RuntimeDefault, aucun jeton de compte de service monté, requêtes et limites depuis les valeurs.
Les clés déclarées secrètes ne viennent que d'une référence à un Secret, jamais d'une valeur ;
leur liste est portée en annotation pour que le contrôle du rendu la voie.
*/}}
{{- define "socle.deployment" -}}
{{- include "socle.valider" . -}}
{{- $v := .Values -}}
{{- $image := printf "%s:%s" (required "[socle:image] valeurs.image.depot est obligatoire" $v.image.depot) (required "[socle:image] valeurs.image.etiquette est obligatoire" $v.image.etiquette) -}}
{{- if $v.image.empreinte }}{{ $image = printf "%s@%s" $image $v.image.empreinte }}{{ end -}}
apiVersion: apps/v1
kind: Deployment
metadata:
  name: {{ $v.nom }}
  labels:
    {{- include "socle.etiquettes" . | nindent 4 }}
  annotations:
    {{- include "socle.marque" "deployment" | nindent 4 }}
spec:
  replicas: {{ $v.repliques | default 1 }}
  revisionHistoryLimit: 3
  selector:
    matchLabels:
      {{- include "socle.selecteur" . | nindent 6 }}
  template:
    metadata:
      labels:
        {{- include "socle.etiquettes" . | nindent 8 }}
      annotations:
        kongruenz.coop/cles-secretes: {{ keys ($v.secrets | default dict) | sortAlpha | join "," | quote }}
    spec:
      serviceAccountName: {{ $v.nom }}
      automountServiceAccountToken: false
      enableServiceLinks: false
      securityContext:
        runAsNonRoot: true
        runAsUser: {{ $v.securite.utilisateur }}
        runAsGroup: {{ $v.securite.groupe }}
        seccompProfile:
          type: RuntimeDefault
      containers:
      - name: {{ $v.nom }}
        image: {{ $image }}
        imagePullPolicy: IfNotPresent
        ports:
        - name: http
          containerPort: {{ $v.port }}
          protocol: TCP
        {{- if or $v.env $v.secrets }}
        env:
        {{- range $nom, $valeur := $v.env }}
        - name: {{ $nom }}
          value: {{ $valeur | quote }}
        {{- end }}
        {{- range $nom, $ref := $v.secrets }}
        - name: {{ $nom }}
          valueFrom:
            secretKeyRef:
              name: {{ $ref.secret }}
              key: {{ $ref.cle }}
        {{- end }}
        {{- end }}
        securityContext:
          runAsNonRoot: true
          privileged: false
          allowPrivilegeEscalation: false
          readOnlyRootFilesystem: true
          capabilities:
            drop:
            - ALL
          seccompProfile:
            type: RuntimeDefault
        resources:
          requests:
            {{- with $v.ressources.requetes }}
            {{- with .cpu }}
            cpu: {{ . | quote }}
            {{- end }}
            {{- with .memoire }}
            memory: {{ . | quote }}
            {{- end }}
            {{- end }}
          limits:
            {{- with $v.ressources.limites }}
            {{- with .cpu }}
            cpu: {{ . | quote }}
            {{- end }}
            {{- with .memoire }}
            memory: {{ . | quote }}
            {{- end }}
            {{- end }}
        {{- with $v.sondes }}
        readinessProbe:
          httpGet:
            path: {{ .pret }}
            port: http
        livenessProbe:
          httpGet:
            path: {{ .sante }}
            port: http
        {{- end }}
        volumeMounts:
        - name: tmp
          mountPath: /tmp
      volumes:
      - name: tmp
        emptyDir:
          sizeLimit: 64Mi
{{- end -}}
