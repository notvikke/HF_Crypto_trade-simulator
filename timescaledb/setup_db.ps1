# Add Timescale Helm repo
helm repo add timescale https://charts.timescale.com
helm repo update

# Install TimescaleDB
# We use the 'timescaledb-single' chart which is a standard single-node deployment
helm upgrade --install timescaledb timescale/timescaledb-single --values timescaledb/values-dev.yaml --wait

# Get the password
$password = kubectl get secret --namespace default timescaledb-credentials -o jsonpath="{.data.PATRONI_SUPERUSER_PASSWORD}"
$decodedPassword = [System.Text.Encoding]::UTF8.GetString([System.Convert]::FromBase64String($password))

Write-Host "TimescaleDB installed!"
Write-Host "Superuser Password: $decodedPassword"
Write-Host "To connect from inside cluster: psql postgres://postgres:$decodedPassword@timescaledb:5432/postgres"
