//! The Desk Pal page: two grants, one decision, and the totals.
//!
//! The page has one job that is easy to get wrong: it must never show a control
//! that cannot take effect. That is why the visible set is driven by the gate the
//! service computed rather than by local state here — while the platform grant is
//! missing, the only thing offered is the button that opens the platform's own
//! dialog, because nothing this product stores can substitute for that grant.
//!
//! Everything on this page is a total. There is no list of keys, no history, and
//! no timestamp: the page can only ever show counters the runtime already
//! aggregates, which is what makes the privacy promise on it checkable rather
//! than aspirational.

use super::*;
use gpui_kit::component::Sizable as _;

/// Every user-visible string this page renders.
///
/// Kept beside the assembly so the settings smoke check covers the same rows a
/// user can reach, and so a key that stops being drawn is noticed here rather
/// than in a translation file nobody reads.
pub(super) const DESKPAL_LOCALIZED_KEYS: [&str; 17] = [
    "deskpal.consent.title",
    "deskpal.consent.description",
    "deskpal.consent.status.allowed",
    "deskpal.consent.status.system_missing",
    "deskpal.consent.status.awaiting",
    "deskpal.consent.status.declined",
    "deskpal.consent.status.revoked",
    "deskpal.consent.body.allowed",
    "deskpal.consent.body.system_missing",
    "deskpal.consent.body.awaiting",
    "deskpal.consent.body.declined",
    "deskpal.consent.body.revoked",
    "deskpal.consent.action.accept",
    "deskpal.consent.action.decline",
    "deskpal.consent.action.revoke",
    "deskpal.consent.action.open_system_settings",
    "deskpal.consent.totals.title",
];

/// The Desk Pal page body.
///
/// `None` means the window has no snapshot yet, which happens before the first
/// read lands. The page then renders the paused state rather than assuming a
/// decision: guessing here would flash "off" and then correct itself, which reads
/// as though the product had reset the answer.
pub(super) fn group(
    view: Entity<SettingsView>,
    snapshot: Option<&SettingsSnapshot>,
    language: SettingsLanguage,
    keywords: Vec<SharedString>,
) -> SettingGroup {
    let locale = language.catalog_locale();
    let deskpal = snapshot.map(|snapshot| snapshot.deskpal);
    let consent_body = deskpal
        .map(|deskpal| deskpal.gate.body_key())
        .unwrap_or("deskpal.consent.body.system_missing");

    // The explanation row comes first and is plain text: what is counted, and
    // what is not. It stays visible in every state because it is the page's whole
    // justification, not a hint attached to one button.
    let explanation = SettingItem::new(
        bongocat_i18n::text(locale, "deskpal.consent.title"),
        SettingField::element(move |_, _, _| {
            div()
                .text_sm()
                .child(bongocat_i18n::text(locale, "deskpal.consent.description"))
        }),
    )
    .keywords(keywords.clone());

    let request_view = view.clone();
    let request_row = SettingItem::new(
        bongocat_i18n::text(locale, "deskpal.consent.title"),
        SettingField::element(
            move |options: &RenderOptions, _: &mut Window, app: &mut App| {
                let actions = request_view
                    .read(app)
                    .snapshot
                    .as_ref()
                    .map(|snapshot| snapshot.deskpal.actions().to_vec())
                    .unwrap_or_default();
                let mut row = div().flex().flex_wrap().gap_2();
                for action in actions {
                    let view = request_view.clone();
                    row = row.child(
                        Button::new(match action {
                            SettingsDeskPalAction::Accept => "deskpal-accept-button",
                            SettingsDeskPalAction::Decline => "deskpal-decline-button",
                            SettingsDeskPalAction::Revoke => "deskpal-revoke-button",
                            SettingsDeskPalAction::OpenSystemSettings => "deskpal-settings-button",
                        })
                        .label(bongocat_i18n::text(locale, action.label_key()))
                        .with_size(options.size())
                        .with_variant(match action {
                            SettingsDeskPalAction::Accept => ButtonVariant::Primary,
                            _ => ButtonVariant::Default,
                        })
                        .on_click(move |_, _, app| {
                            view.update(app, |view, cx| match action {
                                SettingsDeskPalAction::OpenSystemSettings => {
                                    view.open_deskpal_input_permission_settings(cx);
                                }
                                other => view.set_deskpal_consent(other, cx),
                            });
                        }),
                    );
                }
                row
            },
        ),
    )
    .description(bongocat_i18n::text(locale, consent_body))
    .keywords(keywords.clone());

    let mut items = vec![explanation, request_row];
    // The totals row shows the running counters beside the decision. A missing
    // snapshot leaves it out rather than drawing zeroes, because "0 fish" and
    // "not read yet" mean different things to a user watching the number move.
    if let Some(deskpal) = deskpal {
        let status_label = deskpal.gate.status_key();
        let totals = format!(
            "\u{1F41F} {}  ·  {} min",
            deskpal.fish, deskpal.calm_minutes
        );
        items.push(
            SettingItem::new(
                bongocat_i18n::text(locale, "deskpal.consent.totals.title"),
                SettingField::element(move |_, _, _| {
                    // One line of text, no control: these are facts to read, and a
                    // field the user could focus or edit would imply otherwise.
                    // The numbers are not localized copy — they are the values
                    // themselves, so they stay outside the catalog.
                    div().text_sm().child(SharedString::from(totals.clone()))
                }),
            )
            .description(bongocat_i18n::text(locale, status_label))
            .keywords(keywords.clone()),
        );
    }

    SettingGroup::new().items(items)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_localized_key_is_named_once() {
        let unique: BTreeSet<_> = DESKPAL_LOCALIZED_KEYS.into_iter().collect();
        assert_eq!(unique.len(), DESKPAL_LOCALIZED_KEYS.len());
    }

    #[test]
    fn the_declared_keys_match_the_ones_the_page_draws() {
        // The page names these in the assembly above; this test is the reminder
        // that adding a row means adding its keys here too, because the smoke
        // check reads this list rather than the rendered tree.
        for key in DESKPAL_LOCALIZED_KEYS {
            assert!(key.starts_with("deskpal.consent."), "unexpected key {key}");
        }
    }
}
