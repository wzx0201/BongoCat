//! What the Desk Pal page reads and what it can ask for.
//!
//! The settings window and the settings service are on opposite sides of a
//! bounded channel, so every value that crosses it is spelled here rather than
//! borrowed from the crate that owns the rules. The types below mirror
//! `bongocat-deskpal` field for field; that crate keeps the accounting and this
//! one keeps the wire shape, and neither has to depend on the other.
//!
//! Nothing here is a new kind of permission. The platform grant is the same
//! `SettingsInputCapability` the diagnostics page already shows, and the product
//! grant is a stored answer the user gives once. The page needs both at once
//! because it has to explain which one is missing: a switch that cannot take
//! effect is worse than no switch at all.

use super::SettingsInputCapability;

/// The product-level answer to "may aggregate input counts become fish food?".
///
/// Spelled `snake_case` on the wire so a stored answer stays readable, and
/// distinct from the platform grant on purpose: `Denied` means the user said no,
/// which is a different state from never having been asked.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SettingsDeskPalConsent {
    #[default]
    NotAsked,
    Granted,
    Denied,
    Revoked,
}

impl SettingsDeskPalConsent {
    pub const ALL: [Self; 4] = [Self::NotAsked, Self::Granted, Self::Denied, Self::Revoked];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NotAsked => "not_asked",
            Self::Granted => "granted",
            Self::Denied => "denied",
            Self::Revoked => "revoked",
        }
    }

    /// Whether this answer permits accrual on its own.
    pub const fn allows_input(self) -> bool {
        matches!(self, Self::Granted)
    }
}

/// The combined decision, after both grants are read.
///
/// The window renders this rather than recomputing it. A page that derived the
/// answer itself could disagree with the service about whether resources are
/// accruing, and the user would be told one thing while the ledger did another.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SettingsDeskPalGate {
    /// Both grants are present.
    Allowed,
    /// The platform capability is missing, so no counts exist to spend.
    #[default]
    SystemCapabilityMissing,
    /// The product prompt has not been answered.
    AwaitingConsent,
    /// The user declined the product prompt.
    Declined,
    /// The user withdrew a previous grant.
    Revoked,
}

impl SettingsDeskPalGate {
    pub const ALL: [Self; 5] = [
        Self::Allowed,
        Self::SystemCapabilityMissing,
        Self::AwaitingConsent,
        Self::Declined,
        Self::Revoked,
    ];

    pub const fn allows_input(self) -> bool {
        matches!(self, Self::Allowed)
    }

    /// The stable string the window uses to pick a status line.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Allowed => "allowed",
            Self::SystemCapabilityMissing => "system_capability_missing",
            Self::AwaitingConsent => "awaiting_consent",
            Self::Declined => "declined",
            Self::Revoked => "revoked",
        }
    }

    /// The localization key for the one-line status under the switch.
    ///
    /// Spelled in full rather than assembled from [`Self::as_str`], because the
    /// catalog scan in `bongocat-i18n` only sees literals: a composed key would
    /// pass review and then render raw when a translation was missing.
    pub const fn status_key(self) -> &'static str {
        match self {
            Self::Allowed => "deskpal.consent.status.allowed",
            Self::SystemCapabilityMissing => "deskpal.consent.status.system_missing",
            Self::AwaitingConsent => "deskpal.consent.status.awaiting",
            Self::Declined => "deskpal.consent.status.declined",
            Self::Revoked => "deskpal.consent.status.revoked",
        }
    }

    /// The localization key for the sentence that explains this decision.
    pub const fn body_key(self) -> &'static str {
        match self {
            Self::Allowed => "deskpal.consent.body.allowed",
            Self::SystemCapabilityMissing => "deskpal.consent.body.system_missing",
            Self::AwaitingConsent => "deskpal.consent.body.awaiting",
            Self::Declined => "deskpal.consent.body.declined",
            Self::Revoked => "deskpal.consent.body.revoked",
        }
    }
}

/// One control the page can offer.
///
/// The set is closed and small on purpose: every variant here is a decision the
/// service already knows how to carry out, so the window cannot invent a button
/// whose effect nothing implements.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SettingsDeskPalAction {
    /// Answer the product prompt with yes.
    Accept,
    /// Answer the product prompt with no.
    Decline,
    /// Withdraw a previous yes.
    Revoke,
    /// Open the platform's own input permission settings.
    ///
    /// This is the only action available while the platform grant is missing,
    /// because nothing the product stores can substitute for it.
    OpenSystemSettings,
}

impl SettingsDeskPalAction {
    /// The localization key for this control's label.
    pub const fn label_key(self) -> &'static str {
        match self {
            Self::Accept => "deskpal.consent.action.accept",
            Self::Decline => "deskpal.consent.action.decline",
            Self::Revoke => "deskpal.consent.action.revoke",
            Self::OpenSystemSettings => "deskpal.consent.action.open_system_settings",
        }
    }

    /// The effect of pressing this control on the stored product answer.
    ///
    /// `OpenSystemSettings` deliberately returns the answer unchanged: opening a
    /// system dialog is not an answer to the product's question.
    pub const fn apply(self, consent: SettingsDeskPalConsent) -> SettingsDeskPalConsent {
        match self {
            Self::Accept => SettingsDeskPalConsent::Granted,
            Self::Decline => SettingsDeskPalConsent::Denied,
            Self::Revoke => match consent {
                SettingsDeskPalConsent::Granted => SettingsDeskPalConsent::Revoked,
                other => other,
            },
            Self::OpenSystemSettings => consent,
        }
    }
}

/// Everything the Desk Pal page draws, as plain data.
///
/// The counters travel with the decision because the page shows the running
/// totals beside the switch, and a second round trip to read them would let the
/// two disagree on screen.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SettingsDeskPal {
    pub consent: SettingsDeskPalConsent,
    /// The same platform capability the diagnostics page reports.
    pub input_capability: SettingsInputCapability,
    pub gate: SettingsDeskPalGate,
    /// Fish food banked so far. A total, never an event.
    pub fish: u64,
    /// Calm minutes banked so far.
    pub calm_minutes: u64,
}

impl SettingsDeskPal {
    /// Controls the page shows for the current decision, in a fixed order.
    ///
    /// The product controls are withheld while the platform grant is missing.
    /// Offering "turn this on" there would be a control the user can press that
    /// changes stored state and still credits nothing, which reads as a bug.
    pub const fn actions(&self) -> &'static [SettingsDeskPalAction] {
        match self.gate {
            SettingsDeskPalGate::SystemCapabilityMissing => {
                &[SettingsDeskPalAction::OpenSystemSettings]
            }
            SettingsDeskPalGate::AwaitingConsent => &[
                SettingsDeskPalAction::Accept,
                SettingsDeskPalAction::Decline,
            ],
            SettingsDeskPalGate::Declined => &[SettingsDeskPalAction::Accept],
            SettingsDeskPalGate::Allowed => &[SettingsDeskPalAction::Revoke],
            SettingsDeskPalGate::Revoked => &[SettingsDeskPalAction::Accept],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_wire_string_is_distinct() {
        let gates: BTreeSet<_> = SettingsDeskPalGate::ALL
            .into_iter()
            .map(SettingsDeskPalGate::as_str)
            .collect();
        assert_eq!(gates.len(), SettingsDeskPalGate::ALL.len());

        let consents: BTreeSet<_> = SettingsDeskPalConsent::ALL
            .into_iter()
            .map(SettingsDeskPalConsent::as_str)
            .collect();
        assert_eq!(consents.len(), SettingsDeskPalConsent::ALL.len());
    }

    #[test]
    fn only_a_granted_answer_allows_input() {
        for consent in SettingsDeskPalConsent::ALL {
            assert_eq!(
                consent.allows_input(),
                consent == SettingsDeskPalConsent::Granted
            );
        }
    }

    #[test]
    fn only_the_allowed_gate_permits_accrual() {
        for gate in SettingsDeskPalGate::ALL {
            assert_eq!(gate.allows_input(), gate == SettingsDeskPalGate::Allowed);
        }
    }

    #[test]
    fn the_product_switch_is_not_offered_while_the_platform_grant_is_missing() {
        let page = SettingsDeskPal {
            consent: SettingsDeskPalConsent::NotAsked,
            input_capability: SettingsInputCapability::unobserved(),
            gate: SettingsDeskPalGate::SystemCapabilityMissing,
            fish: 0,
            calm_minutes: 0,
        };
        assert_eq!(page.actions(), &[SettingsDeskPalAction::OpenSystemSettings]);
    }

    #[test]
    fn revoking_without_a_grant_leaves_the_answer_alone() {
        assert_eq!(
            SettingsDeskPalAction::Revoke.apply(SettingsDeskPalConsent::NotAsked),
            SettingsDeskPalConsent::NotAsked
        );
        assert_eq!(
            SettingsDeskPalAction::Revoke.apply(SettingsDeskPalConsent::Granted),
            SettingsDeskPalConsent::Revoked
        );
    }

    #[test]
    fn opening_system_settings_is_not_an_answer() {
        for consent in SettingsDeskPalConsent::ALL {
            assert_eq!(
                SettingsDeskPalAction::OpenSystemSettings.apply(consent),
                consent
            );
        }
    }

    #[test]
    fn the_default_page_credits_nothing() {
        let page = SettingsDeskPal::default();
        assert_eq!(page.gate, SettingsDeskPalGate::SystemCapabilityMissing);
        assert!(!page.gate.allows_input());
        assert_eq!(page.fish, 0);
        assert_eq!(page.calm_minutes, 0);
    }
}
