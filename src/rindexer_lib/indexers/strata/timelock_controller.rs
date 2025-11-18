#![allow(non_snake_case)]
use crate::twilio_alerts::{
    format_call_scheduled_alert, format_min_delay_change_alert, TwilioClient,
};
use super::super::super::typings::strata::events::timelock_controller::{
    no_extensions, CallScheduledEvent, MinDelayChangeEvent, TimelockControllerEventType,
};
use alloy::primitives::{I256, U256, U64};
use rindexer::{
    event::callback_registry::EventCallbackRegistry, rindexer_error, rindexer_info,
    EthereumSqlTypeWrapper, PgType, RindexerColorize,
};
use std::path::PathBuf;
use std::sync::Arc;

async fn call_scheduled_handler(manifest_path: &PathBuf, registry: &mut EventCallbackRegistry) {
    let handler = CallScheduledEvent::handler(
        |results, context| async move {
            if results.is_empty() {
                return Ok(());
            }

            let mut postgres_bulk_data: Vec<Vec<EthereumSqlTypeWrapper>> = vec![];

            for result in results.iter() {
                let data = vec![
                    EthereumSqlTypeWrapper::Address(result.tx_information.address),
                    EthereumSqlTypeWrapper::Bytes(result.event_data.id.into()),
                    EthereumSqlTypeWrapper::U256(U256::from(result.event_data.index)),
                    EthereumSqlTypeWrapper::Address(result.event_data.target),
                    EthereumSqlTypeWrapper::U256(U256::from(result.event_data.value)),
                    EthereumSqlTypeWrapper::Bytes(result.event_data.data.clone()),
                    EthereumSqlTypeWrapper::Bytes(result.event_data.predecessor.into()),
                    EthereumSqlTypeWrapper::U256(U256::from(result.event_data.delay)),
                    EthereumSqlTypeWrapper::B256(result.tx_information.transaction_hash),
                    EthereumSqlTypeWrapper::U64(result.tx_information.block_number),
                    EthereumSqlTypeWrapper::DateTimeNullable(
                        result.tx_information.block_timestamp_to_datetime(),
                    ),
                    EthereumSqlTypeWrapper::B256(result.tx_information.block_hash),
                    EthereumSqlTypeWrapper::String(result.tx_information.network.to_string()),
                    EthereumSqlTypeWrapper::U64(result.tx_information.transaction_index),
                    EthereumSqlTypeWrapper::U256(result.tx_information.log_index),
                ];
                postgres_bulk_data.push(data);
            }

            if postgres_bulk_data.is_empty() {
                return Ok(());
            }

            let rows = [
                "contract_address".to_string(),
                "id".to_string(),
                "index".to_string(),
                "target".to_string(),
                "value".to_string(),
                "data".to_string(),
                "predecessor".to_string(),
                "delay".to_string(),
                "tx_hash".to_string(),
                "block_number".to_string(),
                "block_timestamp".to_string(),
                "block_hash".to_string(),
                "network".to_string(),
                "tx_index".to_string(),
                "log_index".to_string(),
            ];

            let result = context
                .database
                .insert_bulk(
                    "strata_timelock_controller.call_scheduled",
                    &rows,
                    &postgres_bulk_data,
                )
                .await;

            if let Err(e) = result {
                rindexer_error!(
                    "TimelockControllerEventType::CallScheduled inserting bulk data: {:?}",
                    e
                );
                return Err(e.to_string());
            }

            rindexer_info!(
                "TimelockController::CallScheduled - {} - {} events",
                "INDEXED".green(),
                results.len(),
            );

            // Send SMS alerts for each event
            if let Ok(twilio) = TwilioClient::from_env() {
                for result in results.iter() {
                    let tx_hash = format!("{:?}", result.tx_information.transaction_hash);
                    let target = format!("{:?}", result.event_data.target);
                    // Convert U256 to f64 for ETH calculation
                    let value_u256 = U256::from(result.event_data.value);
                    let value_eth = value_u256.to_string().parse::<f64>().unwrap_or(0.0) / 1e18;
                    let value_str = format!("{:.4}", value_eth);
                    // Convert U256 to u64 for delay
                    let delay = result.event_data.delay.to::<u64>();
                    let network = &result.tx_information.network.to_string();

                    let message = format_call_scheduled_alert(
                        tx_hash,
                        target,
                        value_str,
                        delay,
                        network,
                    );

                    match twilio.send_sms(message).await {
                        Ok(_) => {
                            rindexer_info!("SMS alert sent for CallScheduled event");
                        }
                        Err(e) => {
                            rindexer_error!("Failed to send SMS alert: {}", e);
                        }
                    }
                }
            } else {
                rindexer_error!("Twilio client not configured - SMS alerts disabled");
            }

            Ok(())
        },
        no_extensions(),
    )
    .await;

    TimelockControllerEventType::CallScheduled(handler)
        .register(manifest_path, registry)
        .await;
}

async fn min_delay_change_handler(manifest_path: &PathBuf, registry: &mut EventCallbackRegistry) {
    let handler = MinDelayChangeEvent::handler(
        |results, context| async move {
            if results.is_empty() {
                return Ok(());
            }

            let mut postgres_bulk_data: Vec<Vec<EthereumSqlTypeWrapper>> = vec![];

            for result in results.iter() {
                let data = vec![
                    EthereumSqlTypeWrapper::Address(result.tx_information.address),
                    EthereumSqlTypeWrapper::U256(U256::from(result.event_data.oldDuration)),
                    EthereumSqlTypeWrapper::U256(U256::from(result.event_data.newDuration)),
                    EthereumSqlTypeWrapper::B256(result.tx_information.transaction_hash),
                    EthereumSqlTypeWrapper::U64(result.tx_information.block_number),
                    EthereumSqlTypeWrapper::DateTimeNullable(
                        result.tx_information.block_timestamp_to_datetime(),
                    ),
                    EthereumSqlTypeWrapper::B256(result.tx_information.block_hash),
                    EthereumSqlTypeWrapper::String(result.tx_information.network.to_string()),
                    EthereumSqlTypeWrapper::U64(result.tx_information.transaction_index),
                    EthereumSqlTypeWrapper::U256(result.tx_information.log_index),
                ];
                postgres_bulk_data.push(data);
            }

            if postgres_bulk_data.is_empty() {
                return Ok(());
            }

            let rows = [
                "contract_address".to_string(),
                "old_duration".to_string(),
                "new_duration".to_string(),
                "tx_hash".to_string(),
                "block_number".to_string(),
                "block_timestamp".to_string(),
                "block_hash".to_string(),
                "network".to_string(),
                "tx_index".to_string(),
                "log_index".to_string(),
            ];

            let result = context
                .database
                .insert_bulk(
                    "strata_timelock_controller.min_delay_change",
                    &rows,
                    &postgres_bulk_data,
                )
                .await;

            if let Err(e) = result {
                rindexer_error!(
                    "TimelockControllerEventType::MinDelayChange inserting bulk data: {:?}",
                    e
                );
                return Err(e.to_string());
            }

            rindexer_info!(
                "TimelockController::MinDelayChange - {} - {} events",
                "INDEXED".green(),
                results.len(),
            );

            // Send SMS alerts for each event
            if let Ok(twilio) = TwilioClient::from_env() {
                for result in results.iter() {
                    let tx_hash = format!("{:?}", result.tx_information.transaction_hash);
                    // Convert U256 to u64 for durations
                    let old_duration = result.event_data.oldDuration.to::<u64>();
                    let new_duration = result.event_data.newDuration.to::<u64>();
                    let network = &result.tx_information.network.to_string();

                    let message = format_min_delay_change_alert(
                        tx_hash,
                        old_duration,
                        new_duration,
                        network,
                    );

                    match twilio.send_sms(message).await {
                        Ok(_) => {
                            rindexer_info!("SMS alert sent for MinDelayChange event");
                        }
                        Err(e) => {
                            rindexer_error!("Failed to send SMS alert: {}", e);
                        }
                    }
                }
            } else {
                rindexer_error!("Twilio client not configured - SMS alerts disabled");
            }

            Ok(())
        },
        no_extensions(),
    )
    .await;

    TimelockControllerEventType::MinDelayChange(handler)
        .register(manifest_path, registry)
        .await;
}
pub async fn timelock_controller_handlers(
    manifest_path: &PathBuf,
    registry: &mut EventCallbackRegistry,
) {
    call_scheduled_handler(manifest_path, registry).await;

    min_delay_change_handler(manifest_path, registry).await;
}
