#![no_std]

use soroban_sdk::{contract, contractimpl, Address, BytesN, Env};

#[contract]
pub struct MassComparisonAnchor;

#[contractimpl]
impl MassComparisonAnchor {
    pub fn anchor(
        env: Env,
        signer: Address,
        batch_id: u32,
        hash: BytesN<32>,
    ) {
        signer.require_auth();

        let storage = env.storage().persistent();

        if storage.has(&batch_id) {
            panic!("Batch already anchored");
        }

        storage.set(&batch_id, &hash);
    }

    pub fn get(
        env: Env,
        batch_id: u32,
    ) -> Option<BytesN<32>> {
        env.storage().persistent().get(&batch_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::testutils::Address as _;

    #[test]
    fn test_anchor_and_get() {
        let env = Env::default();
        env.mock_all_auths();

        let contract_id = env.register(MassComparisonAnchor, ());
        let client = MassComparisonAnchorClient::new(&env, &contract_id);

        let signer = Address::generate(&env);
        let hash = BytesN::from_array(&env, &[7u8; 32]);

        client.anchor(&signer, &1, &hash);

        assert_eq!(client.get(&1), Some(hash));
    }

    #[test]
    #[should_panic]
    fn test_duplicate_rejected() {
        let env = Env::default();
        env.mock_all_auths();

        let contract_id = env.register(MassComparisonAnchor, ());
        let client = MassComparisonAnchorClient::new(&env, &contract_id);

        let signer = Address::generate(&env);
        let hash = BytesN::from_array(&env, &[7u8; 32]);

        client.anchor(&signer, &1, &hash);
        client.anchor(&signer, &1, &hash);
    }
}

#[cfg(test)]
mod authorization_tests {
    use super::*;
    use soroban_sdk::testutils::Address as _;

    #[test]
    #[should_panic]
    fn test_anchor_without_authorization_fails() {
        let env = Env::default();

        // No habilitamos mock_all_auths().
        let contract_id = env.register(MassComparisonAnchor, ());
        let client = MassComparisonAnchorClient::new(&env, &contract_id);

        let signer = Address::generate(&env);
        let hash = BytesN::from_array(&env, &[9u8; 32]);

        // Debe fallar porque no existe autorización del firmante.
        client.anchor(&signer, &2, &hash);
    }
}
