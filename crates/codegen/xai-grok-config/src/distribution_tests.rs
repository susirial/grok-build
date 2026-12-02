use super::{Capability, Distribution};
use strum::IntoEnumIterator;
#[test]
fn stock_allows_every_capability() {
    for capability in Capability::iter() {
        assert!(Distribution::STOCK.allows(capability), "{capability:?}");
    }
}
#[test]
fn a_distribution_withholds_exactly_what_it_names() {
    for withheld in Capability::iter() {
        let distribution = Distribution::withholding(&[withheld]);
        for capability in Capability::iter() {
            assert_eq!(
                capability != withheld,
                distribution.allows(capability),
                "{withheld:?} {capability:?}"
            );
        }
    }
}
#[test]
fn a_default_build_withholds_telemetry_and_error_reporting() {
    let current = Distribution::current();
    assert!(!current.allows(Capability::Telemetry));
    assert!(!current.allows(Capability::ErrorReporting));
    // Everything else stays allowed — notably RemoteFetch, so the model catalog
    // and settings fetches keep working in this build.
    for capability in Capability::iter() {
        if !matches!(
            capability,
            Capability::Telemetry | Capability::ErrorReporting
        ) {
            assert!(current.allows(capability), "{capability:?}");
        }
    }
}
#[test]
fn only_a_withheld_capability_that_a_surface_offers_has_a_refusal() {
    for capability in Capability::iter() {
        assert_eq!(
            None,
            Distribution::STOCK.refusal(capability),
            "{capability:?}"
        );
        let withheld = Distribution::withholding(&[capability]);
        assert_eq!(
            [
                Capability::AccountLogin,
                Capability::RemoteControl,
                Capability::Voice,
            ]
            .contains(&capability),
            withheld.refusal(capability).is_some(),
            "{capability:?}"
        );
    }
}
