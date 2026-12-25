-- Connections whose secret is read from Vaultix (connections gateway X5): the Vaultix reference
-- (vaultix://<project id>/<environment>/<path>#<secret name>), never the value, which the hub
-- reads at each call and does not keep. NULL for a connection whose key is sealed here in
-- sealed_key; with a reference, sealed_key and hint are empty. Under the tenant's row-level
-- security, as the rest of the row. Add-only.
ALTER TABLE devagotchi.connector_keys ADD COLUMN secret_ref TEXT;
