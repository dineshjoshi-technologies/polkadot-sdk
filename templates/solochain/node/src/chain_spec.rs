use sc_service::ChainType;
use solochain_template_runtime::WASM_BINARY;

/// Specialized `ChainSpec`. This is a specialization of the general Substrate ChainSpec type.
pub type ChainSpec = sc_service::GenericChainSpec;

pub fn development_chain_spec() -> Result<ChainSpec, String> {
    Ok(
        ChainSpec::builder(
            WASM_BINARY.ok_or_else(|| "DP Chain Development wasm not available".to_string())?,
            None,
        )
        .with_name("DP Chain Development")
        .with_id("dpchain-dev")
        .with_protocol_id("dpc")
        .with_chain_type(ChainType::Development)
        .with_genesis_config_preset_name(sp_genesis_builder::DEV_RUNTIME_PRESET)
        .build(),
    )
}

pub fn local_chain_spec() -> Result<ChainSpec, String> {
    Ok(
        ChainSpec::builder(
            WASM_BINARY.ok_or_else(|| "DP Chain Local Testnet wasm not available".to_string())?,
            None,
        )
        .with_name("DP Chain Local Testnet")
        .with_id("dpchain-local")
        .with_protocol_id("dpc")
        .with_chain_type(ChainType::Local)
        .with_genesis_config_preset_name(sp_genesis_builder::LOCAL_TESTNET_RUNTIME_PRESET)
        .build(),
    )
}
