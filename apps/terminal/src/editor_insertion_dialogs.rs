//! Keyboard-driven insertion dialogues for snippets and Unicode characters.

use super::*;

impl AppState {
    pub(super) fn open_snippet_chooser(&mut self) {
        let mut choices = self
            .snippet_state
            .project()
            .keys()
            .map(|name| SnippetChoice {
                name: name.clone(),
                personal: false,
            })
            .collect::<Vec<_>>();
        choices.extend(
            self.snippet_state
                .personal()
                .keys()
                .map(|name| SnippetChoice {
                    name: name.clone(),
                    personal: true,
                }),
        );
        choices.sort_by(|left, right| {
            left.name
                .cmp(&right.name)
                .then_with(|| left.personal.cmp(&right.personal))
        });
        if choices.is_empty() {
            self.message =
                "No snippets are available. Use Tools > Manage Snippets to add one.".into();
            return;
        }
        self.snippet_state.set_chooser(SnippetChooser {
            choices,
            selected: 0,
        });
        self.message =
            "Choose a project or personal snippet · Enter continues · Esc cancels".into();
    }

    pub(super) fn open_special_character_picker(&mut self) {
        self.special_character_picker = Some(SpecialCharacterPicker {
            query: String::new(),
            selected: 0,
        });
        self.message = "Search a character name or type U+ followed by its code point · Enter inserts · Esc cancels".into();
    }

    pub(super) fn special_character_choices(&self, query: &str) -> Vec<SpecialCharacterChoice> {
        const CATALOG: &[(char, &str)] = &[
            ('—', "Em dash"),
            ('–', "En dash"),
            ('…', "Ellipsis"),
            ('“', "Left double quotation mark"),
            ('”', "Right double quotation mark"),
            ('‘', "Left single quotation mark"),
            ('’', "Right single quotation mark and apostrophe"),
            ('\u{00a0}', "Non-breaking space"),
            ('\u{2011}', "Non-breaking hyphen"),
            ('\u{00ad}', "Discretionary hyphen"),
            ('•', "Bullet"),
            ('©', "Copyright sign"),
            ('®', "Registered sign"),
            ('™', "Trade mark sign"),
            ('§', "Section sign"),
            ('¶', "Pilcrow"),
            ('†', "Dagger"),
            ('‡', "Double dagger"),
            ('°', "Degree sign"),
            ('£', "Pound sign"),
            ('€', "Euro sign"),
            ('¥', "Yen sign"),
            ('✓', "Check mark"),
        ];
        let query = query.trim();
        let normalized_query = query.to_lowercase();
        let mut choices = Vec::new();
        for recent in &self.editor_preferences.recent_special_characters {
            let Some(character) = recent
                .chars()
                .next()
                .filter(|_| recent.chars().count() == 1)
            else {
                continue;
            };
            let name = CATALOG
                .iter()
                .find(|(candidate, _)| *candidate == character)
                .map_or_else(
                    || "Recently used character".to_owned(),
                    |(_, name)| (*name).to_owned(),
                );
            if normalized_query.is_empty()
                || name.to_lowercase().contains(&normalized_query)
                || character
                    .to_string()
                    .to_lowercase()
                    .contains(&normalized_query)
                || format!("u+{:04x}", character as u32).contains(&normalized_query)
            {
                choices.push(SpecialCharacterChoice {
                    character,
                    name,
                    recent: true,
                });
            }
        }
        for (character, name) in CATALOG {
            if choices.iter().any(|choice| choice.character == *character) {
                continue;
            }
            if normalized_query.is_empty()
                || name.to_lowercase().contains(&normalized_query)
                || character
                    .to_string()
                    .to_lowercase()
                    .contains(&normalized_query)
                || format!("u+{:04x}", *character as u32).contains(&normalized_query)
            {
                choices.push(SpecialCharacterChoice {
                    character: *character,
                    name: (*name).to_owned(),
                    recent: false,
                });
            }
        }
        if let Some(codepoint) = normalized_query
            .strip_prefix("u+")
            .or_else(|| normalized_query.strip_prefix("0x"))
            && let Ok(codepoint) = u32::from_str_radix(codepoint, 16)
            && let Some(character) = char::from_u32(codepoint)
            && !character.is_control()
            && !choices.iter().any(|choice| choice.character == character)
        {
            choices.insert(
                0,
                SpecialCharacterChoice {
                    character,
                    name: "Unicode code point".into(),
                    recent: false,
                },
            );
        }
        choices
    }

    pub(super) fn handle_special_character_picker_key(&mut self, key: KeyEvent) {
        let Some(mut picker) = self.special_character_picker.take() else {
            return;
        };
        match key.code {
            KeyCode::Esc => self.message = "Character insertion cancelled".into(),
            KeyCode::Up => {
                let count = self.special_character_choices(&picker.query).len();
                if count > 0 {
                    picker.selected = if picker.selected == 0 {
                        count - 1
                    } else {
                        picker.selected - 1
                    };
                }
                self.special_character_picker = Some(picker);
            }
            KeyCode::Down => {
                let count = self.special_character_choices(&picker.query).len();
                if count > 0 {
                    picker.selected = (picker.selected + 1) % count;
                }
                self.special_character_picker = Some(picker);
            }
            KeyCode::Backspace => {
                picker.query.pop();
                picker.selected = 0;
                self.special_character_picker = Some(picker);
            }
            KeyCode::Enter => {
                if let Some(choice) = self
                    .special_character_choices(&picker.query)
                    .get(picker.selected)
                    .cloned()
                {
                    let character = choice.character;
                    let character_text = character.to_string();
                    let inserted = self.insert_text_undoably(
                        &character_text,
                        &format!("Inserted {}", choice.name),
                    );
                    if inserted {
                        self.editor_preferences
                            .recent_special_characters
                            .retain(|recent| recent != &character_text);
                        self.editor_preferences
                            .recent_special_characters
                            .insert(0, character_text.clone());
                        self.editor_preferences
                            .recent_special_characters
                            .truncate(12);
                    }
                    if inserted
                        && let Err(error) = save_editor_preferences(
                            self.app.project_root(),
                            &self.editor_preferences,
                        )
                    {
                        self.message = format!(
                            "Character inserted, but recent-character history was not saved: {error}"
                        );
                    }
                } else {
                    self.special_character_picker = Some(picker);
                    self.message =
                        "No matching character · search a name or enter U+codepoint".into();
                }
            }
            KeyCode::Char(character) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                picker.query.push(character);
                picker.selected = 0;
                self.special_character_picker = Some(picker);
            }
            _ => self.special_character_picker = Some(picker),
        }
    }

    pub(super) fn handle_snippet_chooser_key(&mut self, key: KeyEvent) {
        let Some(mut chooser) = self.snippet_state.take_chooser() else {
            return;
        };
        match key.code {
            KeyCode::Esc => self.message = "Snippet insertion cancelled".into(),
            KeyCode::Up if !chooser.choices.is_empty() => {
                chooser.selected = if chooser.selected == 0 {
                    chooser.choices.len() - 1
                } else {
                    chooser.selected - 1
                };
                self.snippet_state.set_chooser(chooser);
            }
            KeyCode::Down if !chooser.choices.is_empty() => {
                chooser.selected = (chooser.selected + 1) % chooser.choices.len();
                self.snippet_state.set_chooser(chooser);
            }
            KeyCode::Enter => {
                if let Some(choice) = chooser.choices.get(chooser.selected) {
                    let command = if choice.personal {
                        "snippet-user-insert"
                    } else {
                        "snippet-insert"
                    };
                    self.mode = Some(':');
                    self.prompt = format!("{command} {} ", choice.name);
                    self.message = format!(
                        "Insert {} snippet {} · add any name=value fields, then press Enter",
                        if choice.personal {
                            "personal"
                        } else {
                            "project"
                        },
                        choice.name
                    );
                }
            }
            _ => self.snippet_state.set_chooser(chooser),
        }
    }
}
