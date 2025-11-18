# Quick Start Guide

Get your TimelockController monitor up and running in 5 minutes.

## Step 1: Configure Environment

Copy and edit the `.env` file:

```bash
cp .env.example .env
nano .env  # or use your preferred editor
```

**Required values:**
- `MAINNET_RPC_URL` - Your Ethereum RPC endpoint
- `TIMELOCK_CONTRACT_ADDRESS` - The TimelockController contract to monitor
- `START_BLOCK` - Block number to start indexing from
- `TWILIO_ACCOUNT_SID` - From your Twilio console
- `TWILIO_AUTH_TOKEN` - From your Twilio console
- `TWILIO_PHONE_NUMBER` - Your Twilio phone number (E.164 format: +1234567890)
- `ALERT_PHONE_NUMBER` - Your phone number for alerts (E.164 format: +0987654321)
- `POSTGRES_PASSWORD` - Choose a secure database password

## Step 2: Start the Services

```bash
docker compose up -d
```

This will:
1. Pull PostgreSQL image
2. Build the Rust application
3. Start both containers
4. Begin indexing from START_BLOCK

## Step 3: Verify It's Working

Check the logs:
```bash
docker compose logs -f strata-monitor
```

You should see:
```
Connected to Ethereum node
Monitoring TimelockController at: 0x...
Starting block monitoring...
```

Check health status:
```bash
curl http://localhost:8080/health
```

## Step 4: Test SMS Alerts

The monitor will automatically send SMS alerts when events are detected.

To test manually, you can trigger a test event on your TimelockController, or wait for a real event.

## Monitoring

**View live logs:**
```bash
docker compose logs -f strata-monitor
```

**Check database:**
```bash
docker compose exec postgresql psql -U postgres -d strata
\dt strata_timelock_controller.*
SELECT * FROM strata_timelock_controller.call_scheduled LIMIT 5;
```

**Restart services:**
```bash
docker compose restart
```

**Stop everything:**
```bash
docker compose down
```

## Troubleshooting

### SMS Not Sending?

1. Check Twilio credentials are correct
2. Verify phone numbers are in E.164 format (+1234567890)
3. For trial accounts, verify recipient in Twilio console
4. Check logs: `docker compose logs strata-monitor | grep -i sms`

### No Events Being Indexed?

1. Verify `START_BLOCK` is before any events
2. Check RPC URL is accessible
3. Confirm contract address is correct
4. Look for errors in logs

### Container Won't Start?

1. Check Docker is running
2. Verify `.env` file exists and has all required variables
3. Check logs: `docker compose logs`

## Next Steps

- Review the full [README.md](README.md) for advanced configuration
- Set up monitoring/alerting for the health endpoint
- Configure database backups
- Review security best practices for production

## Need Help?

- Check logs: `docker compose logs`
- Review rindexer docs: https://rindexer.xyz/docs
- Twilio API docs: https://www.twilio.com/docs/sms
