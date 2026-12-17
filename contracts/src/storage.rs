use soroban_sdk::{contracttype, symbol_short, Env, Symbol};

const DEFAULT_STORAGE_THRESHOLD: u32 = 100_000;

#[derive(Clone, Copy)]
#[contracttype]
pub enum StorageKey {
    EntryCount,
    Threshold,
}

/// Increment or decrement the contract's tracked storage entry count.
pub fn track_storage_entry(env: &Env, added: bool) {
    let mut count: u32 = env
        .storage()
        .instance()
        .get(&StorageKey::EntryCount)
        .unwrap_or(0);
    count = if added {
        count.saturating_add(1)
    } else {
        count.saturating_sub(1)
    };
    env.storage()
        .instance()
        .set(&StorageKey::EntryCount, &count);

    let threshold: u32 = env
        .storage()
        .instance()
        .get(&StorageKey::Threshold)
        .unwrap_or(DEFAULT_STORAGE_THRESHOLD);
    if count > threshold {
        env.events().publish(
            (symbol_short!("storage"), symbol_short!("alert")),
            (count, threshold),
        );
    }
}

/// Set the storage entry threshold that emits an alert event.
pub fn set_storage_threshold(env: &Env, threshold: u32) {
    env.storage()
        .instance()
        .set(&StorageKey::Threshold, &threshold);
}

/// View the total number of tracked persistent and instance storage entries.
pub fn get_storage_size(env: &Env) -> u32 {
    env.storage()
        .instance()
        .get(&StorageKey::EntryCount)
        .unwrap_or(0)
}

pub fn storage_event_payload(env: &Env) -> (u32, u32) {
    let count = get_storage_size(env);
    let threshold = env
        .storage()
        .instance()
        .get(&StorageKey::Threshold)
        .unwrap_or(DEFAULT_STORAGE_THRESHOLD);
    (count, threshold)
}

pub fn storage_alert_name() -> Symbol {
    symbol_short!("storage")
}
