# Strata TimelockController Monitor

Real-time monitoring and alerting system for TimelockController events on Ethereum. Built with [rindexer](https://rindexer.xyz) and Rust.

## Features

- **Event Monitoring**: Indexes `CallScheduled` and `MinDelayChange` events from TimelockController contracts
- **SMS Alerts**: Sends instant SMS notifications via Twilio when events are detected
- **Persistent Storage**: Stores all events in PostgreSQL for historical analysis
- **Docker Support**: Fully containerized deployment with Docker Compose
- **Health Monitoring**: Built-in health check endpoint on port 8080

## Architecture

```
┌─────────────────┐      ┌──────────────────┐      ┌──────────────┐
│  Ethereum RPC   │─────▶│  Rindexer        │─────▶│  PostgreSQL  │
│                 │      │  Event Indexer    │      │   Database   │
└─────────────────┘      └──────────────────┘      └──────────────┘
                                 │
                                 │
                                 ▼
                         ┌──────────────────┐
                         │  Twilio SMS API  │
                         │  Alert System    │
                         └──────────────────┘
```

## Prerequisites

- Docker and Docker Compose
- Ethereum RPC endpoint (Infura, Alchemy, etc.)
- Twilio account with SMS capability
- TimelockController contract address

## Setup

### 1. Environment Configuration

Create a `.env` file in the `strata` directory:

```bash
# Ethereum Configuration
MAINNET_RPC_URL=https://mainnet.infura.io/v3/YOUR_PROJECT_ID
TIMELOCK_CONTRACT_ADDRESS=0xYourTimelockContractAddress
START_BLOCK=18000000

# Twilio Configuration
TWILIO_ACCOUNT_SID=ACxxxxxxxxxxxxxxxxxxxxxxxxxxxx
TWILIO_AUTH_TOKEN=your_auth_token
TWILIO_PHONE_NUMBER=+1234567890
ALERT_PHONE_NUMBER=+0987654321

# Database Configuration
DATABASE_URL=postgresql://postgres:password@postgresql:5432/strata
POSTGRES_PASSWORD=your_secure_password
```

### 2. Deploy with Docker Compose

```bash
# Build and start all services
docker compose up -d

# View logs
docker compose logs -f strata-monitor

# Check health status
curl http://localhost:8080/health
```

### 3. Local Development

For local development without Docker:

```bash
# Install dependencies
cargo build

# Start PostgreSQL
docker compose up -d postgresql

# Run the indexer
source .env
cargo run --release -- --indexer
```

## Monitored Events

### CallScheduled

Triggered when a new operation is scheduled in the timelock.

**Event Fields:**
- `id`: Operation identifier
- `index`: Batch index (for batch operations)
- `target`: Target contract address
- `value`: ETH value to send
- `data`: Encoded function call
- `predecessor`: Required predecessor operation
- `delay`: Execution delay in seconds

**SMS Alert Format:**
```
🚨 TimelockController Alert!

Function: CallScheduled

Target: 0x1234...5678
Value: 0.0000 ETH
Delay: 172800 seconds (48.00 hours)

Transaction: https://etherscan.io/tx/0x...
```

### MinDelayChange

Triggered when the timelock's minimum delay is updated.

**Event Fields:**
- `oldDuration`: Previous delay in seconds
- `newDuration`: New delay in seconds

**SMS Alert Format:**
```
🚨 TimelockController Alert!

Function: MinDelayChange

Old Delay: 86400 seconds (24.00 hours)
New Delay: 172800 seconds (48.00 hours)

Transaction: https://etherscan.io/tx/0x...
```

## Database Schema

All events are stored in PostgreSQL with the following tables:

**strata_timelock_controller.call_scheduled**
- `contract_address`: Address
- `id`: Bytes32
- `index`: U256
- `target`: Address
- `value`: U256
- `data`: Bytes
- `predecessor`: Bytes32
- `delay`: U256
- `tx_hash`: Bytes32
- `block_number`: U64
- `block_timestamp`: DateTime
- `block_hash`: Bytes32
- `network`: String
- `tx_index`: U64
- `log_index`: U256

**strata_timelock_controller.min_delay_change**
- `contract_address`: Address
- `old_duration`: U256
- `new_duration`: U256
- `tx_hash`: Bytes32
- `block_number`: U64
- `block_timestamp`: DateTime
- `block_hash`: Bytes32
- `network`: String
- `tx_index`: U64
- `log_index`: U256

## Configuration

### rindexer.yaml

The main configuration file defines:
- Network settings (RPC URL, chain ID)
- Contract address and ABI location
- Events to monitor
- Start block for historical indexing
- Storage configuration

### Updating Monitored Contract

To monitor a different TimelockController:

1. Update `TIMELOCK_CONTRACT_ADDRESS` in `.env`
2. Set `START_BLOCK` to the deployment block
3. Restart the service: `docker compose restart strata-monitor`

### Adding More Events

To monitor additional events:

1. Add event definitions to `abis/TimelockController.abi.json`
2. Update `rindexer.yaml` to include new events
3. Regenerate code: `rindexer codegen typings && rindexer codegen indexer`
4. Implement SMS formatting in `src/twilio_alerts.rs`
5. Update handlers in `src/rindexer_lib/indexers/strata/timelock_controller.rs`
6. Rebuild: `docker compose build`

## Health Monitoring

The application exposes a health endpoint at `http://localhost:8080/health`

Returns:
- Database connection status
- Indexing status
- Sync status

Use this for monitoring in production environments.

## Troubleshooting

### No SMS Alerts Received

1. Check Twilio credentials in `.env`
2. Verify phone numbers are in E.164 format (+1234567890)
3. For trial accounts, ensure recipient number is verified in Twilio console
4. Check logs: `docker compose logs strata-monitor | grep -i twilio`

### Events Not Being Indexed

1. Verify RPC connection: `curl $MAINNET_RPC_URL`
2. Check contract address is correct
3. Ensure START_BLOCK is before the events you want to capture
4. View indexer logs: `docker compose logs -f strata-monitor`

### Database Connection Errors

1. Ensure PostgreSQL is running: `docker compose ps`
2. Verify DATABASE_URL in `.env`
3. Check PostgreSQL logs: `docker compose logs postgresql`

## Production Deployment

### Security Best Practices

1. **Never commit `.env` file** - add to `.gitignore`
2. **Use secrets management** - Consider AWS Secrets Manager, HashiCorp Vault
3. **Limit RPC access** - Use API keys with appropriate rate limits
4. **Secure database** - Use strong passwords, enable SSL
5. **Monitor costs** - Set up Twilio spending limits

### Scaling

For high-volume contracts:
- Increase PostgreSQL resources
- Use connection pooling
- Consider batching SMS alerts
- Implement rate limiting for SMS

### Backup

Regular PostgreSQL backups are recommended:

```bash
docker compose exec postgresql pg_dump -U postgres strata > backup.sql
```

## Development

### Project Structure

```
strata/
├── src/
│   ├── main.rs                 # Application entry point
│   ├── twilio_alerts.rs        # SMS alert module
│   └── rindexer_lib/          # Generated rindexer code
├── abis/
│   └── TimelockController.abi.json
├── rindexer.yaml              # Rindexer configuration
├── Dockerfile
├── docker-compose.yml
└── Cargo.toml
```

### Regenerating Code

After updating `rindexer.yaml` or ABI:

```bash
rindexer codegen typings
rindexer codegen indexer
```

## License

MIT

## Support

For issues or questions:
- Rindexer documentation: https://rindexer.xyz/docs
- Twilio API docs: https://www.twilio.com/docs/sms
