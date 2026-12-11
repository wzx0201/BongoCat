//! Reading, deciding and writing the Desk Pal save.
//!
//! Three things happen between the settings page and the save file, and they are
//! kept apart on purpose:
//!
//! * the platform capability is a fact to read,
//! * the product answer is a decision the user made once and stored,
//! * the gate is what the two of those produce, and it is the only thing that
//!   decides whether counters become resources.
//!
//! The page renders the gate rather than computing it. A page that derived its
//! own answer could show "on" while the ledger was not moving, which is the one
//! failure mode a privacy switch must never have.

use std::io;

use bongocat_deskpal::{AccrualGate, ConsentState, DeskPalSave, SystemCapability, evaluate_gate};
use bongocat_ui_protocol::{
    SettingsDeskPal, SettingsDeskPalAction, SettingsDeskPalConsent, SettingsDeskPalGate,
    SettingsError, SettingsInputCapability,
};

/// Ask the platform for the dialog that can actually grant input access.
///
/// The two platforms are not symmetric here, and pretending otherwise would be
/// worse than saying so: macOS owns a permission dialog the product may trigger,
/// while Windows has no such dialog — the capability is the process's elevation,
/// which only a relaunch can change. On Windows this reports a failure the page
/// turns into guidance instead of a button that appears to work and does nothing.
///
/// The product answer is deliberately untouched either way. Opening a system
/// dialog is not an answer to the product's question, and the user still has to
/// decide that separately.
#[cfg(target_os = "macos")]
pub(super) fn open_input_permission_settings() -> Result<(), SettingsError> {
    // The call both requests and reports; the return value is "still denied"
    // as often as not, which is a normal outcome rather than a failure here.
    // The page re-reads the capability afterwards, so the truth comes from that
    // read rather than from this return value.
    let _ = bongocat_platform::request_input_monitoring_permission();
    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub(super) fn open_input_permission_settings() -> Result<(), SettingsError> {
    // Spelled in full rather than imported: the import would be dead on macOS,
    // where this function does not exist, and `-D warnings` counts that as an
    // error on exactly the platform that cannot see the use.
    Err(SettingsError::new(
        bongocat_ui_protocol::SettingsErrorCode::ConfigPermissionDenied,
    ))
}

/// The save loaded from disk, or the default one when there is nothing to read.
///
/// A save that cannot be parsed is replaced rather than reported. The alternative
/// is a switch that stays stuck on "granted" because a byte was corrupted years
/// ago, which is the wrong default for a privacy decision: a fresh save starts at
/// `NotAsked` and the user is asked again.
pub(super) fn load(path: &std::path::Path) -> DeskPalSave {
    let Ok(bytes) = std::fs::read(path) else {
        return DeskPalSave::default();
    };
    let Ok(json) = String::from_utf8(bytes) else {
        return DeskPalSave::default();
    };
    DeskPalSave::decode(&json).unwrap_or_default()
}

/// Persist the save with the same owner-only atomic replacement the rest of the
/// product uses.
pub(super) fn store(path: &std::path::Path, save: &DeskPalSave) -> io::Result<()> {
    let json = save
        .encode()
        .map_err(|error| io::Error::other(error.to_owned()))?;
    bongocat_storage::write_private_atomic(path, json.as_bytes())
}

/// The product answer after one control is pressed.
///
/// `OpenSystemSettings` is carried here as "no change" rather than rejected,
/// because the caller has already decided what to show; this function only
/// answers what the stored value becomes.
pub(super) fn consent_after_action(
    current: ConsentState,
    action: SettingsDeskPalAction,
) -> ConsentState {
    match action {
        SettingsDeskPalAction::Accept => current.respond(true),
        SettingsDeskPalAction::Decline => current.respond(false),
        SettingsDeskPalAction::Revoke => current.revoke(),
        SettingsDeskPalAction::OpenSystemSettings => current,
    }
}

/// Translate the deskpal crate's consent into its wire spelling.
pub(super) const fn consent_to_wire(consent: ConsentState) -> SettingsDeskPalConsent {
    match consent {
        ConsentState::NotAsked => SettingsDeskPalConsent::NotAsked,
        ConsentState::Granted => SettingsDeskPalConsent::Granted,
        ConsentState::Denied => SettingsDeskPalConsent::Denied,
        ConsentState::Revoked => SettingsDeskPalConsent::Revoked,
    }
}

/// Translate the deskpal crate's gate into its wire spelling.
pub(super) const fn gate_to_wire(gate: AccrualGate) -> SettingsDeskPalGate {
    match gate {
        AccrualGate::Allowed => SettingsDeskPalGate::Allowed,
        AccrualGate::SystemCapabilityMissing => SettingsDeskPalGate::SystemCapabilityMissing,
        AccrualGate::AwaitingConsent => SettingsDeskPalGate::AwaitingConsent,
        AccrualGate::Declined => SettingsDeskPalGate::Declined,
        AccrualGate::Revoked => SettingsDeskPalGate::Revoked,
    }
}

/// Build the page projection from the save and the platform capability.
///
/// The capability is passed in rather than probed here so the caller can reuse
/// the value it already cached for the diagnostics page within the same snapshot.
/// Two probes in one snapshot could disagree, and the page would then name the
/// wrong reason for a switch that does nothing.
pub(super) fn project(save: &DeskPalSave, capability: SettingsInputCapability) -> SettingsDeskPal {
    let system = SystemCapability {
        name: capability.name,
        available: capability.available,
    };
    let gate = evaluate_gate(system, save.consent);
    SettingsDeskPal {
        consent: consent_to_wire(save.consent),
        input_capability: capability,
        gate: gate_to_wire(gate),
        fish: save.fish,
        calm_minutes: save.calm_minutes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bongocat_ui_protocol::SettingsDeskPalGate;

    fn capability(available: bool) -> SettingsInputCapability {
        SettingsInputCapability {
            name: "input_monitoring",
            available,
        }
    }

    #[test]
    fn a_missing_platform_grant_beats_a_product_grant() {
        let save = DeskPalSave::default().respond(true);
        let page = project(&save, capability(false));
        assert_eq!(page.gate, SettingsDeskPalGate::SystemCapabilityMissing);
        assert_eq!(page.consent, SettingsDeskPalConsent::Granted);
        assert!(!page.gate.allows_input());
    }

    #[test]
    fn both_grants_produce_the_allowed_gate() {
        let save = DeskPalSave::default().respond(true);
        let page = project(&save, capability(true));
        assert_eq!(page.gate, SettingsDeskPalGate::Allowed);
        assert!(page.gate.allows_input());
    }

    #[test]
    fn every_answer_maps_to_its_own_wire_value() {
        for consent in [
            ConsentState::NotAsked,
            ConsentState::Granted,
            ConsentState::Denied,
            ConsentState::Revoked,
        ] {
            let save = DeskPalSave {
                consent,
                ..DeskPalSave::default()
            };
            let page = project(&save, capability(true));
            assert_eq!(page.consent.as_str(), consent_to_wire(consent).as_str());
        }
    }

    #[test]
    fn opening_system_settings_does_not_answer_the_product_prompt() {
        for consent in [
            ConsentState::NotAsked,
            ConsentState::Granted,
            ConsentState::Denied,
            ConsentState::Revoked,
        ] {
            assert_eq!(
                consent_after_action(consent, SettingsDeskPalAction::OpenSystemSettings),
                consent
            );
        }
    }

    #[test]
    fn the_actions_round_trip_through_the_save() {
        let mut save = DeskPalSave::default();
        save = save_with(save, SettingsDeskPalAction::Accept);
        assert_eq!(save.consent, ConsentState::Granted);
        save = save_with(save, SettingsDeskPalAction::Revoke);
        assert_eq!(save.consent, ConsentState::Revoked);
        save = save_with(save, SettingsDeskPalAction::Decline);
        assert_eq!(save.consent, ConsentState::Denied);
        save = save_with(save, SettingsDeskPalAction::Accept);
        assert_eq!(save.consent, ConsentState::Granted);
    }

    fn save_with(save: DeskPalSave, action: SettingsDeskPalAction) -> DeskPalSave {
        DeskPalSave {
            consent: consent_after_action(save.consent, action),
            ..save
        }
    }

    #[test]
    fn a_save_round_trips_through_the_file() {
        let directory = tempfile::tempdir().expect("tempdir");
        let path = directory.path().join("deskpal-save.json");
        let save = DeskPalSave::default().respond(true);
        store(&path, &save).expect("store");
        assert_eq!(load(&path), save);
    }

    #[test]
    fn a_missing_save_reads_as_a_fresh_one() {
        let directory = tempfile::tempdir().expect("tempdir");
        let path = directory.path().join("absent.json");
        assert_eq!(load(&path), DeskPalSave::default());
    }

    #[test]
    fn a_corrupt_save_reads_as_a_fresh_one() {
        let directory = tempfile::tempdir().expect("tempdir");
        let path = directory.path().join("deskpal-save.json");
        std::fs::write(&path, b"{not json").expect("seed");
        assert_eq!(load(&path), DeskPalSave::default());
    }

    /// A save written by a newer build must not be read as if it were this one.
    /// The deskpal crate refuses the version, and the loader turns that refusal
    /// into a fresh save rather than a half-understood one.
    #[test]
    fn a_future_save_version_reads_as_a_fresh_one() {
        let directory = tempfile::tempdir().expect("tempdir");
        let path = directory.path().join("deskpal-save.json");
        std::fs::write(
            &path,
            br#"{"schema_version":99,"consent":"granted","fish":10,"calm_minutes":5}"#,
        )
        .expect("seed");
        assert_eq!(load(&path), DeskPalSave::default());
    }
}
