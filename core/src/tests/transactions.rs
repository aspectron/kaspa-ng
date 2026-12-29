use crate::network::{BASIC_TRANSACTION_MASS, Network};
use kaspa_addresses::{Address, Version};
use kaspa_consensus_core::{
    config::params::Params,
    mass::MassCalculator,
    subnets::SUBNETWORK_ID_NATIVE,
    tx::{Transaction, TransactionInput, TransactionOutput},
};
use kaspa_txscript::pay_to_address_script;
use kaspa_wallet_core::tx::SIGNATURE_SIZE;

#[test]
fn basic_transaction_mass_matches_payment_with_change() {
    for network in Network::iter() {
        let params = Params::from(network);
        let output = |key| {
            let address = Address::new(network.into(), Version::PubKey, &[key; 32]);
            TransactionOutput::new(100_000_000, pay_to_address_script(&address))
        };
        let input = TransactionInput::new(
            Default::default(),
            vec![0; SIGNATURE_SIZE as usize],
            u64::MAX,
            1,
        );
        let tx = Transaction::new(
            0,
            vec![input],
            vec![output(1), output(2)],
            0,
            SUBNETWORK_ID_NATIVE,
            0,
            vec![],
        );

        // The overview and TPS estimates assume a payment with no extra storage mass.
        let mass =
            MassCalculator::new_with_consensus_params(&params).calc_non_contextual_masses(&tx);
        assert_eq!(
            mass.normalized_max(&params.block_mass_cofactors()),
            BASIC_TRANSACTION_MASS,
            "{network}"
        );
    }
}
