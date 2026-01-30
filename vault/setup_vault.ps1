# Check if Heap is initialized
helm repo add hashicorp https://helm.releases.hashicorp.com
helm repo update

# Install Vault in Dev mode
helm install vault hashicorp/vault --values vault/values-dev.yaml

# Wait for Vault to be ready
Write-Host "Waiting for Vault to be ready..."
Start-Sleep -Seconds 15

# Load secrets from .env (Handling simple key=value parsing)
$envContent = Get-Content -Path ".env"
$apiKey = ($envContent | Select-String "BINANCE_TESTNET_API_KEY").ToString().Split('=')[1].Trim()
$secretKey = ($envContent | Select-String "BINANCE_TESTNET_SECRET_KEY").ToString().Split('=')[1].Trim()

# Exec into Vault pod to enable KV engine and put secrets
# Note: In dev mode, root token is "root" by default, and KV v2 is enabled at secret/
kubectl exec vault-0 -- vault login root
kubectl exec vault-0 -- vault kv put secret/binance apiKey=$apiKey secretKey=$secretKey

Write-Host "Vault setup complete. Secrets stored at secret/binance."
