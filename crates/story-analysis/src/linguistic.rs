//! Pure linguistic measures used by the author-facing analysis reports.

use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnglishReadabilityMeasures {
    pub words: usize,
    pub sentences: usize,
    pub letters: usize,
    pub syllables: usize,
    pub polysyllabic_words: usize,
    pub long_words: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReadabilityTextMeasures {
    pub words: usize,
    pub sentences: usize,
    pub letters: usize,
    pub long_words: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LexicalDiversityMeasures {
    pub tokens: usize,
    pub types: usize,
    pub hdd_42: Option<f64>,
    pub mattr_100: Option<f64>,
    pub mtld: f64,
}

/// Case-insensitive word-form diversity using the same Unicode word
/// boundaries as the language-specific readability reports. This deliberately
/// reports conventional descriptive measures rather than inferring literary
/// quality or treating a short passage as representative of a whole book.
pub fn lexical_diversity_measures(text: &str) -> Option<LexicalDiversityMeasures> {
    let words = text
        .unicode_words()
        .map(str::to_lowercase)
        .collect::<Vec<_>>();
    if words.is_empty() {
        return None;
    }
    let types = words
        .iter()
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    Some(LexicalDiversityMeasures {
        tokens: words.len(),
        types,
        hdd_42: hypergeometric_distribution_diversity(&words, 42),
        mattr_100: moving_average_type_token_ratio(&words, 100),
        mtld: mean_textual_lexical_diversity(&words, 0.72),
    })
}

/// Hypergeometric distribution diversity (HD-D) using an expected 42-token
/// draw without replacement. Each word type contributes its probability of
/// appearing at least once, divided by the draw size.
pub fn hypergeometric_distribution_diversity(words: &[String], draws: usize) -> Option<f64> {
    if draws == 0 || words.len() < draws {
        return None;
    }
    let total = words.len();
    let mut frequencies = std::collections::HashMap::<&str, usize>::new();
    for word in words {
        *frequencies.entry(word.as_str()).or_default() += 1;
    }
    let expected_types = frequencies
        .values()
        .map(|frequency| {
            let outside_type = total - frequency;
            let probability_absent = if outside_type < draws {
                0.0
            } else {
                (0..draws).fold(1.0, |probability, offset| {
                    probability * (outside_type - offset) as f64 / (total - offset) as f64
                })
            };
            1.0 - probability_absent
        })
        .sum::<f64>();
    Some(expected_types / draws as f64)
}

/// Moving-average type-token ratio with the conventional 100-token window.
/// The rolling frequency table keeps this linear in manuscript length.
pub fn moving_average_type_token_ratio(words: &[String], window: usize) -> Option<f64> {
    if window == 0 || words.len() < window {
        return None;
    }
    let mut frequencies = std::collections::HashMap::<&str, usize>::new();
    for word in &words[..window] {
        *frequencies.entry(word.as_str()).or_default() += 1;
    }
    let mut distinct = frequencies.len();
    let mut total = distinct as f64 / window as f64;
    let windows = words.len() - window + 1;
    for start in 1..windows {
        let outgoing = words[start - 1].as_str();
        if let Some(count) = frequencies.get_mut(outgoing) {
            *count -= 1;
            if *count == 0 {
                frequencies.remove(outgoing);
                distinct -= 1;
            }
        }
        let incoming = words[start + window - 1].as_str();
        let count = frequencies.entry(incoming).or_default();
        if *count == 0 {
            distinct += 1;
        }
        *count += 1;
        total += distinct as f64 / window as f64;
    }
    Some(total / windows as f64)
}

/// Mean forward/reverse MTLD using the LexicalRichness reference definition:
/// complete factors end when TTR reaches 0.72, and a trailing partial factor
/// is weighted by its distance from TTR 1.0. WIDE's Unicode word tokenizer and
/// lowercase policy are shared with the basic diversity measures above.
pub fn mean_textual_lexical_diversity(words: &[String], threshold: f64) -> f64 {
    fn directional<'a>(words: impl Iterator<Item = &'a String>, threshold: f64) -> f64 {
        let mut terms = std::collections::HashSet::<&str>::new();
        let mut tokens_in_factor = 0usize;
        let mut factors = 0.0;
        let mut tokens = 0usize;
        let mut last_ttr = 1.0;
        for word in words {
            tokens += 1;
            tokens_in_factor += 1;
            terms.insert(word.as_str());
            last_ttr = terms.len() as f64 / tokens_in_factor as f64;
            if last_ttr <= threshold {
                factors += 1.0;
                terms.clear();
                tokens_in_factor = 0;
            }
        }
        if tokens_in_factor > 0 {
            factors += (1.0 - last_ttr) / (1.0 - threshold);
        }
        if factors == 0.0 {
            factors = 1.0;
        }
        tokens as f64 / factors
    }

    let forward = directional(words.iter(), threshold);
    let reverse = directional(words.iter().rev(), threshold);
    (forward + reverse) / 2.0
}

pub fn estimated_english_syllables(word: &str) -> usize {
    let lower = word.to_lowercase();
    let characters = lower.chars().collect::<Vec<_>>();
    let vowel = |character: char| {
        matches!(
            character,
            'a' | 'e'
                | 'i'
                | 'o'
                | 'u'
                | 'y'
                | 'á'
                | 'é'
                | 'í'
                | 'ó'
                | 'ú'
                | 'à'
                | 'è'
                | 'ì'
                | 'ò'
                | 'ù'
                | 'â'
                | 'ê'
                | 'î'
                | 'ô'
                | 'û'
                | 'ä'
                | 'ë'
                | 'ï'
                | 'ö'
                | 'ü'
                | 'ã'
                | 'õ'
                | 'å'
        )
    };
    let mut groups = 0usize;
    let mut previous_vowel = false;
    for character in &characters {
        let current_vowel = vowel(*character);
        if current_vowel && !previous_vowel {
            groups += 1;
        }
        previous_vowel = current_vowel;
    }
    let silent_terminal_e = characters.last() == Some(&'e') && !lower.ends_with("le") && groups > 1;
    groups.saturating_sub(usize::from(silent_terminal_e)).max(1)
}

/// Estimate Spanish syllable nuclei for the Fernández-Huerta readability
/// measure. Unstressed i/u/ü combine with adjacent vowel nuclei; written
/// accents on weak vowels mark hiatus. This is a deterministic orthographic
/// estimate, not a pronunciation dictionary.
pub fn estimated_spanish_syllables(word: &str) -> usize {
    let chars = word.to_lowercase().chars().collect::<Vec<_>>();
    let is_vowel = |character: char| {
        matches!(
            character,
            'a' | 'e' | 'i' | 'o' | 'u' | 'á' | 'é' | 'í' | 'ó' | 'ú' | 'ü'
        )
    };
    let mut pronounced = Vec::with_capacity(chars.len());
    for (index, character) in chars.iter().copied().enumerate() {
        // An h between vowels is silent and does not itself break a diphthong.
        if character == 'h'
            && index > 0
            && index + 1 < chars.len()
            && is_vowel(chars[index - 1])
            && is_vowel(chars[index + 1])
        {
            continue;
        }
        pronounced.push(character);
    }
    if pronounced.as_slice() == ['y'] {
        return 1;
    }
    let mut syllables = 0usize;
    let mut index = 0usize;
    while index < pronounced.len() {
        let character = pronounced[index];
        let terminal_y = character == 'y' && index + 1 == pronounced.len();
        if !is_vowel(character) && !terminal_y {
            index += 1;
            continue;
        }
        let start = index;
        index += 1;
        while index < pronounced.len() {
            let next_is_vowel = is_vowel(pronounced[index])
                || (pronounced[index] == 'y' && index + 1 == pronounced.len());
            if !next_is_vowel {
                break;
            }
            index += 1;
        }
        let strong_nuclei = pronounced[start..index]
            .iter()
            .filter(|vowel| matches!(vowel, 'a' | 'e' | 'o' | 'á' | 'é' | 'í' | 'ó' | 'ú'))
            .count();
        syllables = syllables.saturating_add(if strong_nuclei > 0 {
            strong_nuclei
        } else {
            (index - start).div_ceil(2)
        });
    }
    syllables.max(1)
}

pub fn readability_text_measures(text: &str) -> Option<ReadabilityTextMeasures> {
    let words = text.unicode_words().collect::<Vec<_>>();
    let word_count = words.len();
    if word_count == 0 {
        return None;
    }
    let mut sentences = 0usize;
    let mut has_sentence_content = false;
    let mut chars = text.char_indices().peekable();
    while let Some((_, character)) = chars.next() {
        if character.is_alphanumeric() {
            has_sentence_content = true;
        }
        if !matches!(character, '.' | '?' | '!') {
            continue;
        }
        let next_non_closing = chars
            .clone()
            .find(|(_, next)| !matches!(next, '"' | '\'' | ')' | ']' | '}' | '”' | '’' | '»'));
        if next_non_closing.is_none_or(|(_, next)| next.is_whitespace()) && has_sentence_content {
            sentences += 1;
            has_sentence_content = false;
        }
    }
    if has_sentence_content {
        sentences += 1;
    }
    if sentences == 0 {
        return None;
    }
    Some(ReadabilityTextMeasures {
        words: word_count,
        sentences,
        letters: words
            .iter()
            .map(|word| {
                word.chars()
                    .filter(|character| character.is_alphabetic())
                    .count()
            })
            .sum(),
        long_words: words
            .iter()
            .filter(|word| {
                word.chars()
                    .filter(|character| character.is_alphabetic())
                    .count()
                    > 6
            })
            .count(),
    })
}

pub fn english_readability_measures(text: &str) -> Option<EnglishReadabilityMeasures> {
    let text_measures = readability_text_measures(text)?;
    let words = text.unicode_words().collect::<Vec<_>>();
    let syllable_counts = words
        .iter()
        .map(|word| estimated_english_syllables(word))
        .collect::<Vec<_>>();
    Some(EnglishReadabilityMeasures {
        words: text_measures.words,
        sentences: text_measures.sentences,
        letters: text_measures.letters,
        syllables: syllable_counts.iter().sum(),
        polysyllabic_words: syllable_counts.iter().filter(|count| **count >= 3).count(),
        long_words: text_measures.long_words,
    })
}

pub fn analytics_lexical_diversity_rows(text: &str) -> Vec<String> {
    let Some(measures) = lexical_diversity_measures(text) else {
        return vec!["Lexical diversity · unavailable · sample contains no word tokens".into()];
    };
    let ttr = measures.types as f64 / measures.tokens as f64;
    let guiraud = measures.types as f64 / (measures.tokens as f64).sqrt();
    let mut rows = vec![format!(
        "Lexical diversity · {} Unicode word tokens · {} distinct case-insensitive word forms",
        measures.tokens, measures.types
    )];
    rows.push(format!(
        "Lexical diversity · Type-token ratio (TTR) · {ttr:.3}"
    ));
    rows.push(format!("Lexical diversity · Guiraud's R · {guiraud:.3}"));
    if measures.tokens >= 2 {
        let herdan = (measures.types as f64).ln() / (measures.tokens as f64).ln();
        rows.push(format!("Lexical diversity · Herdan's C · {herdan:.3}"));
    } else {
        rows.push(
            "Lexical diversity · Herdan's C · unavailable · requires at least 2 tokens".into(),
        );
    }
    rows.push(format!(
        "Lexical diversity · Measure of Textual Lexical Diversity (MTLD; threshold 0.72) · {:.3}{}",
        measures.mtld,
        if measures.tokens < 100 {
            " · short sample (<100 tokens); unstable"
        } else {
            ""
        }
    ));
    rows.push(match measures.mattr_100 {
        Some(value) => format!(
            "Lexical diversity · Moving-average TTR (MATTR; 100-word window) · {value:.3}"
        ),
        None => "Lexical diversity · Moving-average TTR (MATTR; 100-word window) · unavailable · requires at least 100 word tokens".into(),
    });
    rows.push(match measures.hdd_42 {
        Some(value) => format!("Lexical diversity · Hypergeometric distribution diversity (HD-D; 42-word draw) · {value:.3}"),
        None => "Lexical diversity · Hypergeometric distribution diversity (HD-D; 42-word draw) · unavailable · requires at least 42 word tokens".into(),
    });
    rows.push(
        "Lexical diversity method · Unicode word boundaries, Unicode lowercase, punctuation excluded; TTR varies with sample length and all measures are descriptive only".into(),
    );
    rows
}

pub fn analytics_readability_rows(language: &str, text: &str) -> Vec<String> {
    let normalized_language = language.trim().to_ascii_lowercase();
    let language_name = match normalized_language.split(['-', '_']).next().unwrap_or("") {
        "en" => "English",
        "sv" => "Swedish",
        "es" => "Spanish",
        _ => "unsupported language",
    };
    let mut rows = vec![format!(
        "Linguistic analysis · {language_name} ({}) · active prose documents",
        if language.trim().is_empty() {
            "und"
        } else {
            language.trim()
        }
    )];
    let method = match language_name {
        "English" => "deterministic English formulae with estimated syllables",
        "Swedish" => {
            "Swedish LIX: average words per sentence plus the percentage of words longer than six letters"
        }
        "Spanish" => {
            "Fernández-Huerta Spanish reading-ease formula (1959) with estimated syllable nuclei; this is a linguistic measure, not an assessment of literary quality"
        }
        _ => "language-specific formula unavailable",
    };
    rows.push(format!(
        "Linguistic method · {method}; language comes from each document's effective language; active scenes and structural prose include excluded content; loaded unsaved buffers included"
    ));
    rows.extend(analytics_lexical_diversity_rows(text));
    if language_name == "unsupported language" {
        rows.push(format!(
            "Readability · unavailable · no approved language-appropriate formula is implemented for {}",
            if language.trim().is_empty() { "und" } else { language.trim() }
        ));
        return rows;
    }
    if language_name == "Swedish" {
        let Some(measures) = readability_text_measures(text) else {
            rows.push("Readability · unavailable · sample contains no complete sentence".into());
            return rows;
        };
        rows.push(format!(
            "Readability sample · {} words · {} sentences · {} letters",
            measures.words, measures.sentences, measures.letters
        ));
        if measures.words < 100 || measures.sentences < 3 {
            rows.push(format!(
                "Readability sample is short · scores are unstable below 100 words and 3 sentences (current: {} words, {} sentences)",
                measures.words, measures.sentences
            ));
        }
        let words = measures.words as f64;
        let lix = measures.words as f64 / measures.sentences as f64
            + measures.long_words as f64 * 100.0 / words;
        rows.push(format!("Readability · LIX · {lix:.1}"));
        return rows;
    }
    if language_name == "Spanish" {
        let Some(measures) = readability_text_measures(text) else {
            rows.push("Readability · unavailable · sample contains no complete sentence".into());
            return rows;
        };
        let syllables = text
            .unicode_words()
            .map(estimated_spanish_syllables)
            .sum::<usize>();
        rows.push(format!(
            "Readability sample · {} words · {} sentences · {} letters · {} estimated Spanish syllables",
            measures.words, measures.sentences, measures.letters, syllables
        ));
        if measures.words < 100 || measures.sentences < 3 {
            rows.push(format!(
                "Readability sample is short · scores are unstable below 100 words and 3 sentences (current: {} words, {} sentences)",
                measures.words, measures.sentences
            ));
        }
        let words = measures.words as f64;
        let syllables_per_100_words = syllables as f64 * 100.0 / words;
        let sentences_per_100_words = measures.sentences as f64 * 100.0 / words;
        rows.push(format!(
            "Readability · Fernández-Huerta Reading Ease · {:.1}",
            206.84 - 0.60 * syllables_per_100_words - 1.02 * sentences_per_100_words
        ));
        return rows;
    }
    let Some(measures) = english_readability_measures(text) else {
        rows.push("Readability · unavailable · sample contains no complete sentence".into());
        return rows;
    };
    rows.push(format!(
        "Readability sample · {} words · {} sentences · {} letters · {} estimated syllables",
        measures.words, measures.sentences, measures.letters, measures.syllables
    ));
    if measures.words < 100 || measures.sentences < 3 {
        rows.push(format!(
            "Readability sample is short · scores are unstable below 100 words and 3 sentences (current: {} words, {} sentences)",
            measures.words, measures.sentences
        ));
    }
    let words = measures.words as f64;
    let sentences = measures.sentences as f64;
    let syllables = measures.syllables as f64;
    let letters_per_100_words = measures.letters as f64 * 100.0 / words;
    let sentences_per_100_words = sentences * 100.0 / words;
    let words_per_sentence = words / sentences;
    let syllables_per_word = syllables / words;
    let long_words_per_100_words = measures.long_words as f64 * 100.0 / words;
    rows.extend([
        format!(
            "Readability · Flesch Reading Ease · {:.1}",
            206.835 - 1.015 * words_per_sentence - 84.6 * syllables_per_word
        ),
        format!(
            "Readability · Flesch–Kincaid Grade Level · {:.1}",
            0.39 * words_per_sentence + 11.8 * syllables_per_word - 15.59
        ),
        format!(
            "Readability · Gunning Fog · {:.1}",
            0.4 * (words_per_sentence + 100.0 * measures.polysyllabic_words as f64 / words)
        ),
        format!(
            "Readability · Coleman–Liau Index · {:.1}",
            0.0588 * letters_per_100_words - 0.296 * sentences_per_100_words - 15.8
        ),
        format!(
            "Readability · Automated Readability Index · {:.1}",
            4.71 * measures.letters as f64 / words + 0.5 * words_per_sentence - 21.43
        ),
        format!(
            "Readability · LIX · {:.1}",
            words_per_sentence + long_words_per_100_words
        ),
    ]);
    if measures.sentences >= 30 {
        rows.push(format!(
            "Readability · SMOG · {:.1}",
            1.043 * (measures.polysyllabic_words as f64 * (30.0 / sentences)).sqrt() + 3.1291
        ));
    } else {
        rows.push(format!(
            "Readability · SMOG · unavailable · requires at least 30 sentences (current: {})",
            measures.sentences
        ));
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::{
        hypergeometric_distribution_diversity, mean_textual_lexical_diversity,
        moving_average_type_token_ratio,
    };

    #[test]
    fn lexical_diversity_mattr_and_mtld_match_published_reference_examples() {
        let repeating_cycle = (0..90)
            .map(|index| ["red", "blue", "green"][index % 3].to_owned())
            .collect::<Vec<_>>();
        assert_eq!(mean_textual_lexical_diversity(&repeating_cycle, 0.72), 5.0);

        let unique = (0..100)
            .map(|index| format!("word{index}"))
            .collect::<Vec<_>>();
        assert_eq!(moving_average_type_token_ratio(&unique, 100), Some(1.0));
        assert_eq!(mean_textual_lexical_diversity(&unique, 0.72), 100.0);

        let alternating = (0..101)
            .map(|index| if index % 2 == 0 { "a" } else { "b" }.to_owned())
            .collect::<Vec<_>>();
        assert_eq!(
            moving_average_type_token_ratio(&alternating, 100),
            Some(0.02)
        );
        assert_eq!(
            moving_average_type_token_ratio(&alternating[..99], 100),
            None
        );

        let two_types = (0..42)
            .map(|index| if index % 2 == 0 { "red" } else { "blue" }.to_owned())
            .collect::<Vec<_>>();
        assert_eq!(
            hypergeometric_distribution_diversity(&two_types, 42),
            Some(2.0 / 42.0)
        );
        assert_eq!(
            hypergeometric_distribution_diversity(&unique[..41], 42),
            None
        );
        assert_eq!(
            hypergeometric_distribution_diversity(&unique[..42], 42),
            Some(1.0)
        );
    }
}
