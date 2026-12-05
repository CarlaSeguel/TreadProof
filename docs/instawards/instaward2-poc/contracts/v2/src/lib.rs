#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, contracterror,
    Address, BytesN, Env,
};

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Registry,
    Signer,
    Record(Address, u64),
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AnchorRecord {
    pub registry: Address,
    pub batch_id: u64,
    pub signer: Address,
    pub hash: BytesN<32>,
}

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum AnchorError {
    InvalidRegistry = 1,
    DuplicateAnchor = 2,
    InvalidHash = 3,
}

#[contract]
pub struct MassComparisonAnchorV2;

#[contractimpl]
impl MassComparisonAnchorV2 {

    pub fn __constructor(
        env: Env,
        registry: Address,
        signer: Address,
    ) {
        env.storage().instance().set(
            &DataKey::Registry, &registry
        );

        env.storage().instance().set(
            &DataKey::Signer, &signer
        );
    }

    pub fn anchor(
        env: Env,
        registry: Address,
        batch_id: u64,
        hash: BytesN<32>,
    ) -> Result<(), AnchorError> {

        let expected_registry: Address = env
            .storage()
            .instance()
            .get(&DataKey::Registry)
            .unwrap();

        let signer: Address = env
            .storage()
            .instance()
            .get(&DataKey::Signer)
            .unwrap();

        signer.require_auth();

        if registry != expected_registry {
            return Err(AnchorError::InvalidRegistry);
        }

        if hash == BytesN::from_array(&env, &[0u8; 32]) {
            return Err(AnchorError::InvalidHash);
        }

        let key = DataKey::Record(
            registry.clone(), batch_id
        );

        let storage = env.storage().persistent();

        if storage.has(&key) {
            return Err(AnchorError::DuplicateAnchor);
        }

        let record = AnchorRecord {
            registry,
            batch_id,
            signer,
            hash,
        };

        storage.set(&key, &record);

        Ok(())
    }

    pub fn get(
        env: Env,
        registry: Address,
        batch_id: u64,
    ) -> Option<AnchorRecord> {

        let key = DataKey::Record(registry, batch_id);

        env.storage().persistent().get(&key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{
        testutils::{Address as _, MockAuth, MockAuthInvoke},
        IntoVal,
    };

    #[test]
    fn test_anchor_and_get() {
        let env = Env::default();
        let registry = Address::generate(&env);
        let signer = Address::generate(&env);

        let id = env.register(
            MassComparisonAnchorV2,
            (&registry, &signer),
        );

        let client = MassComparisonAnchorV2Client::new(&env, &id);
        let hash = BytesN::from_array(&env, &[7u8; 32]);

        client.mock_auths(&[MockAuth {
            address: &signer,
            invoke: &MockAuthInvoke {
                contract: &id,
                fn_name: "anchor",
                args: (&registry, 4u64, &hash).into_val(&env),
                sub_invokes: &[],
            },
        }]).anchor(&registry, &4, &hash);

        let record = client.get(&registry, &4).unwrap();

        assert_eq!(record.registry, registry);
        assert_eq!(record.batch_id, 4);
        assert_eq!(record.signer, signer);
        assert_eq!(record.hash, hash);
    }

    #[test]
    fn test_duplicate_rejected() {
        let env = Env::default();
        env.mock_all_auths();

        let registry = Address::generate(&env);
        let signer = Address::generate(&env);

        let id = env.register(
            MassComparisonAnchorV2,
            (&registry, &signer),
        );

        let client = MassComparisonAnchorV2Client::new(&env, &id);
        let hash = BytesN::from_array(&env, &[7u8; 32]);
        let altered = BytesN::from_array(&env, &[9u8; 32]);

        client.anchor(&registry, &4, &hash);

        assert_eq!(
            client.try_anchor(&registry, &4, &altered),
            Err(Ok(AnchorError::DuplicateAnchor))
        );

        assert_eq!(
            client.get(&registry, &4).unwrap().hash,
            hash
        );
    }

    #[test]
    fn test_wrong_registry_rejected() {
        let env = Env::default();
        env.mock_all_auths();

        let registry = Address::generate(&env);
        let wrong_registry = Address::generate(&env);
        let signer = Address::generate(&env);

        let id = env.register(
            MassComparisonAnchorV2,
            (&registry, &signer),
        );

        let client = MassComparisonAnchorV2Client::new(&env, &id);
        let hash = BytesN::from_array(&env, &[7u8; 32]);

        assert_eq!(
            client.try_anchor(&wrong_registry, &4, &hash),
            Err(Ok(AnchorError::InvalidRegistry))
        );

        assert!(client.get(&wrong_registry, &4).is_none());
    }

    #[test]
    fn test_zero_hash_rejected() {
        let env = Env::default();
        env.mock_all_auths();

        let registry = Address::generate(&env);
        let signer = Address::generate(&env);

        let id = env.register(
            MassComparisonAnchorV2,
            (&registry, &signer),
        );

        let client = MassComparisonAnchorV2Client::new(&env, &id);
        let hash = BytesN::from_array(&env, &[0u8; 32]);

        assert_eq!(
            client.try_anchor(&registry, &4, &hash),
            Err(Ok(AnchorError::InvalidHash))
        );

        assert!(client.get(&registry, &4).is_none());
    }

    #[test]
    #[should_panic(expected = "Error(Auth, InvalidAction)")]
    fn test_wrong_signer_rejected() {
        let env = Env::default();

        let registry = Address::generate(&env);
        let signer = Address::generate(&env);
        let wrong_signer = Address::generate(&env);

        let id = env.register(
            MassComparisonAnchorV2,
            (&registry, &signer),
        );

        let client = MassComparisonAnchorV2Client::new(&env, &id);
        let hash = BytesN::from_array(&env, &[7u8; 32]);

        client.mock_auths(&[MockAuth {
            address: &wrong_signer,
            invoke: &MockAuthInvoke {
                contract: &id,
                fn_name: "anchor",
                args: (&registry, 4u64, &hash).into_val(&env),
                sub_invokes: &[],
            },
        }]).anchor(&registry, &4, &hash);
    }

    #[test]
    fn test_unregistered_batch_returns_none() {
        let env = Env::default();

        let registry = Address::generate(&env);
        let signer = Address::generate(&env);

        let id = env.register(
            MassComparisonAnchorV2,
            (&registry, &signer),
        );

        let client = MassComparisonAnchorV2Client::new(&env, &id);

        assert!(client.get(&registry, &999).is_none());
    }
}
