{{- define "haiiie-external-replica.name" -}}
{{- printf "%s-replica" .Release.Name -}}
{{- end -}}
{{- define "haiiie-external-replica.selector" -}}
app.kubernetes.io/name: haiiie-external-replica
app.kubernetes.io/instance: {{ .Release.Name }}
{{- end -}}
{{- define "haiiie-external-replica.validate" -}}
{{- $endpoint := required "leader.endpoint is required" .Values.leader.endpoint -}}
{{- if not (regexMatch "^https?://[A-Za-z0-9._:-]+(:[0-9]+)?$" $endpoint) -}}
{{- fail "leader.endpoint must be an HTTP(S) host and port URL without a path" -}}
{{- end -}}
{{- if and (hasPrefix "http://" $endpoint) (not .Values.leader.allowInsecure) -}}
{{- fail "HTTP replication requires leader.allowInsecure=true" -}}
{{- end -}}
{{- if and (hasPrefix "https://" $endpoint) (not .Values.leader.tls.secretName) -}}
{{- fail "HTTPS replication requires leader.tls.secretName" -}}
{{- end -}}
{{- if and (hasPrefix "http://" $endpoint) .Values.leader.tls.secretName -}}
{{- fail "leader.tls.secretName is only used with HTTPS" -}}
{{- end -}}
{{- if not .Values.yesno.storage.storageClassName -}}
{{- fail "yesno.storage.storageClassName is required for the replica PVC" -}}
{{- end -}}
{{- end -}}
