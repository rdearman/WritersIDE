//! Derived writing-goal, challenge-history, and session-history projections.
//!
//! These calculations are kept separate from terminal dispatch and challenge
//! lifecycle so they can be exercised directly against persisted records.

use super::*;

pub(super) fn writing_goal_graph_rows(app: &WriterApp) -> Vec<String> {
    let as_of = time::OffsetDateTime::now_utc().unix_timestamp();
    let goals = match app.list_writing_goals(false) {
        Ok(goals) => goals,
        Err(error) => return vec![format!("Writing goal ledger unavailable: {error}")],
    };
    if goals.is_empty() {
        return vec!["No custom writing goals recorded".into()];
    }
    let mut rows = Vec::new();
    for goal in goals {
        rows.push(format!(
            "Writing goal · {} · target {} · baseline {} · success metric {}",
            goal.title, goal.target_words, goal.baseline_words, goal.success_metric
        ));
        match app.writing_goal_progress(&goal.id, as_of) {
            Ok(points) => {
                let split = points
                    .iter()
                    .position(|point| point.projected)
                    .unwrap_or(points.len());
                let start = split.saturating_sub(7);
                let end = (split + 7).min(points.len());
                rows.extend(
                    points
                        .into_iter()
                        .skip(start)
                        .take(end - start)
                        .map(|point| {
                            let actual = if goal.success_metric == "raw" {
                                point.raw_words
                            } else {
                                point.real_words
                            };
                            let scale = goal.target_words.max(1) as f64;
                            let target_bar = ((point.target_words.max(0) as f64 / scale) * 12.0)
                                .round()
                                .clamp(0.0, 12.0)
                                as usize;
                            let actual_bar = actual.map(|value| {
                                ((value.max(0) as f64 / scale) * 12.0)
                                    .round()
                                    .clamp(0.0, 12.0) as usize
                            });
                            format!(
                                "  {} target {:>7} {} actual {:>7} {}{}",
                                point.date,
                                point.target_words,
                                "─".repeat(target_bar),
                                actual.map_or_else(|| "future".into(), |value| value.to_string()),
                                actual_bar.map_or_else(String::new, |count| "█".repeat(count)),
                                if point.projected { " projected" } else { "" }
                            )
                        }),
                );
            }
            Err(error) => rows.push(format!("  Progress unavailable: {error}")),
        }
    }
    rows
}

pub(super) fn writing_goal_weekly_rows(
    app: &WriterApp,
    goal_id: &str,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let goal = app
        .list_writing_goals(true)?
        .into_iter()
        .find(|goal| goal.id == goal_id)
        .ok_or("writing goal not found")?;
    let points =
        app.writing_goal_progress(goal_id, time::OffsetDateTime::now_utc().unix_timestamp())?;
    let mut prior_target = goal.baseline_words;
    let mut prior_raw = goal.baseline_words;
    let mut prior_real = goal.baseline_words;
    Ok(points
        .chunks(7)
        .map(|week| {
            let last = week.last().expect("week chunks are non-empty");
            let target_delta = last.target_words.saturating_sub(prior_target);
            prior_target = last.target_words;
            let raw_delta = last.raw_words.map(|raw| {
                let delta = raw.saturating_sub(prior_raw);
                prior_raw = raw;
                delta
            });
            let real_delta = last.real_words.map(|real| {
                let delta = real.saturating_sub(prior_real);
                prior_real = real;
                delta
            });
            format!(
                "{}–{} target pace +{} words · raw {} · real {}{}",
                week.first().map_or("?", |point| point.date.as_str()),
                last.date,
                target_delta,
                raw_delta.map_or_else(|| "future".into(), |value| format!("+{value}")),
                real_delta.map_or_else(|| "future".into(), |value| format!("+{value}")),
                if last.projected { " (projected)" } else { "" }
            )
        })
        .collect())
}

pub(super) fn challenge_progress_rows(
    challenges: &[story_storage::WritingChallengeRecord],
) -> Vec<String> {
    if challenges.is_empty() {
        return vec!["No writing challenge sessions recorded".into()];
    }
    challenges
        .iter()
        .map(|challenge| {
            let written = challenge.words_written.unwrap_or(0);
            let filled = if challenge.target_words == 0 {
                0
            } else {
                ((u64::from(written).saturating_mul(20) / u64::from(challenge.target_words))
                    .min(20)) as usize
            };
            let bar = format!("{}{}", "█".repeat(filled), "░".repeat(20 - filled));
            let elapsed = challenge
                .ended_at
                .unwrap_or(challenge.deadline_at)
                .saturating_sub(challenge.started_at)
                .max(0);
            format!(
                "Challenge · {} · {written}/{} words · {bar} · {} · {} · {elapsed}s · lost {} · pauses {}",
                challenge.mode,
                challenge.target_words,
                challenge.outcome,
                challenge.started_at,
                challenge.words_deleted,
                challenge.pauses_consumed
            )
        })
        .collect()
}

pub(super) fn challenge_hall_rows(
    challenges: &[story_storage::WritingChallengeRecord],
) -> Vec<String> {
    let failures = challenges
        .iter()
        .filter(|challenge| challenge.outcome == "timeout" || challenge.outcome == "quit")
        .collect::<Vec<_>>();
    let lost = failures
        .iter()
        .map(|challenge| u64::from(challenge.words_deleted))
        .sum::<u64>();
    let best = challenges
        .iter()
        .filter(|challenge| challenge.outcome == "success")
        .map(|challenge| challenge.words_written.unwrap_or(0))
        .max()
        .unwrap_or(0);
    let mut rows = vec![format!(
        "Hall of Shame · {} failed/quit · {lost} words lost · personal best {best} words",
        failures.len()
    )];
    rows.extend(failures.into_iter().map(|challenge| {
        format!(
            "Failed challenge · {} retained · {} deleted · {} pauses · {}",
            challenge.words_written.unwrap_or(0),
            challenge.words_deleted,
            challenge.pauses_consumed,
            if challenge.outcome == "quit" {
                "YOU QUIT BEFORE THE WORDS DID"
            } else {
                "TIME WON THIS ROUND"
            }
        )
    }));
    rows
}

pub(super) fn daily_writing_rows(
    challenges: &[story_storage::WritingChallengeRecord],
) -> Vec<String> {
    let mut days = BTreeMap::<String, (u64, usize)>::new();
    for challenge in challenges {
        let Some(words) = challenge.words_written else {
            continue;
        };
        let Ok(timestamp) = time::OffsetDateTime::from_unix_timestamp(challenge.started_at) else {
            continue;
        };
        let date = format!(
            "{:04}-{:02}-{:02}",
            timestamp.year(),
            u8::from(timestamp.month()),
            timestamp.day()
        );
        let entry = days.entry(date).or_default();
        entry.0 = entry.0.saturating_add(u64::from(words));
        entry.1 += 1;
    }
    let maximum = days.values().map(|entry| entry.0).max().unwrap_or(0);
    let mut cumulative = 0u64;
    days.into_iter()
        .map(|(date, (words, sessions))| {
            cumulative = cumulative.saturating_add(words);
            let filled = words
                .saturating_mul(20)
                .checked_div(maximum)
                .unwrap_or(0)
                .min(20) as usize;
            let bar = "█".repeat(filled);
            let session_label = if sessions == 1 { "session" } else { "sessions" };
            format!("{date}  {bar}  {words} words · {sessions} {session_label} · {cumulative} cumulative")
        })
        .collect()
}

pub(super) fn challenge_streak_rows(
    challenges: &[story_storage::WritingChallengeRecord],
    today_utc_day: i64,
) -> Vec<String> {
    let success_days = challenges
        .iter()
        .filter(|challenge| challenge.outcome == "success")
        .filter(|challenge| challenge.words_written.is_some_and(|words| words > 0))
        .map(|challenge| challenge.started_at.div_euclid(86_400))
        .collect::<BTreeSet<_>>();
    if success_days.is_empty() {
        return vec!["Challenge streak · no successful challenge days yet".into()];
    }
    let mut best = 0usize;
    let mut run = 0usize;
    let mut previous: Option<i64> = None;
    for day in &success_days {
        run = if previous.is_some_and(|prior| prior.saturating_add(1) == *day) {
            run + 1
        } else {
            1
        };
        best = best.max(run);
        previous = Some(*day);
    }
    let latest = *success_days.last().expect("non-empty success days");
    let mut current = 0usize;
    if latest >= today_utc_day.saturating_sub(1) {
        let mut day = latest;
        while success_days.contains(&day) {
            current += 1;
            let Some(previous_day) = day.checked_sub(1) else {
                break;
            };
            day = previous_day;
        }
    }
    vec![format!(
        "Challenge streak · current {current} days · best {best} days · completed positive-word challenges"
    )]
}

pub(super) fn daily_session_rows(sessions: &[story_storage::WritingSessionRecord]) -> Vec<String> {
    let mut days = BTreeMap::<String, (i64, usize)>::new();
    for session in sessions {
        let Some(delta) = session.words_delta else {
            continue;
        };
        let Ok(timestamp) = time::OffsetDateTime::from_unix_timestamp(session.started_at) else {
            continue;
        };
        let date = format!(
            "{:04}-{:02}-{:02}",
            timestamp.year(),
            u8::from(timestamp.month()),
            timestamp.day()
        );
        let entry = days.entry(date).or_default();
        entry.0 = entry.0.saturating_add(delta);
        entry.1 += 1;
    }
    let maximum = days
        .values()
        .map(|entry| entry.0.unsigned_abs())
        .max()
        .unwrap_or(0);
    let mut cumulative = 0i64;
    days.into_iter()
        .map(|(date, (delta, count))| {
            cumulative = cumulative.saturating_add(delta);
            let filled = delta
                .unsigned_abs()
                .saturating_mul(20)
                .checked_div(maximum)
                .unwrap_or(0)
                .min(20) as usize;
            let sign = if delta < 0 { "−" } else { "" };
            format!(
                "Drafting · {date}  {sign}{}  {delta:+} words · {count} sessions · {cumulative:+} cumulative",
                "█".repeat(filled)
            )
        })
        .collect()
}

pub(super) fn writing_streak_rows(
    sessions: &[story_storage::WritingSessionRecord],
    today_utc_day: i64,
) -> Vec<String> {
    let active_days = sessions
        .iter()
        .filter(|session| session.status == "completed")
        .filter(|session| session.words_delta.is_some_and(|delta| delta > 0))
        .map(|session| session.started_at.div_euclid(86_400))
        .collect::<BTreeSet<_>>();
    if active_days.is_empty() {
        return vec!["Writing streak · no completed positive-word days yet".into()];
    }

    let mut best = 0usize;
    let mut run = 0usize;
    let mut previous = None;
    for day in &active_days {
        run = if previous.is_some_and(|prior| prior + 1 == *day) {
            run + 1
        } else {
            1
        };
        best = best.max(run);
        previous = Some(*day);
    }
    let latest = *active_days.last().expect("non-empty active days");
    let mut current = 0usize;
    if latest >= today_utc_day.saturating_sub(1) {
        let mut day = latest;
        while active_days.contains(&day) {
            current += 1;
            let Some(previous_day) = day.checked_sub(1) else {
                break;
            };
            day = previous_day;
        }
    }
    vec![format!(
        "Writing streak · current {current} days · best {best} days · based on completed sessions with positive word deltas"
    )]
}

pub(super) fn scene_writing_rows(
    sessions: &[story_storage::WritingSessionRecord],
    scenes: &[story_analysis::SceneAnalysisInput],
) -> Vec<String> {
    let titles = scenes
        .iter()
        .map(|scene| (scene.scene_id.as_str(), scene.title.as_str()))
        .collect::<BTreeMap<_, _>>();
    let mut totals = BTreeMap::<String, (i64, usize, i64, i64)>::new();
    let mut series = BTreeMap::<(String, String), (i64, usize, i64)>::new();
    for session in sessions {
        let (Some(scene_id), Some(delta)) = (session.scene_id, session.words_delta) else {
            continue;
        };
        let id = scene_id.to_string();
        let entry = totals.entry(id.clone()).or_default();
        entry.0 = entry.0.saturating_add(delta);
        entry.1 += 1;
        let elapsed = session
            .ended_at
            .map(|ended| ended.saturating_sub(session.started_at).max(0))
            .unwrap_or(0);
        entry.2 = entry.2.saturating_add(elapsed);
        if session.status == "completed" {
            entry.3 = entry.3.saturating_add(delta);
        }
        let Ok(timestamp) = time::OffsetDateTime::from_unix_timestamp(session.started_at) else {
            continue;
        };
        let date = format!(
            "{:04}-{:02}-{:02}",
            timestamp.year(),
            u8::from(timestamp.month()),
            timestamp.day()
        );
        let entry = series.entry((id, date)).or_default();
        entry.0 = entry.0.saturating_add(delta);
        entry.1 += 1;
        entry.2 = entry.2.saturating_add(elapsed);
    }
    let mut rows = totals
        .into_iter()
        .map(|(id, (delta, count, seconds, completed_delta))| {
            let productivity = if seconds > 0 {
                completed_delta.saturating_mul(3_600) / seconds
            } else {
                0
            };
            format!(
                "Scene writing · {} · {delta:+} net words · {count} sessions · {} focused time · {productivity} completed words/hour",
                titles.get(id.as_str()).copied().unwrap_or("Deleted scene"),
                display_duration(seconds)
            )
        })
        .collect::<Vec<_>>();
    let mut maxima = BTreeMap::<String, u64>::new();
    for ((id, _), (delta, _, _)) in &series {
        let maximum = maxima.entry(id.clone()).or_default();
        *maximum = (*maximum).max(delta.unsigned_abs());
    }
    rows.extend(series.into_iter().map(|((id, date), (delta, count, seconds))| {
        let maximum = maxima.get(&id).copied().unwrap_or(0);
        let filled = delta
            .unsigned_abs()
            .saturating_mul(12)
            .checked_div(maximum)
            .unwrap_or(0)
            .min(12) as usize;
        let sign = if delta < 0 { "−" } else { "" };
        format!(
            "Scene history · {} · {date} · {sign}{} {delta:+} words · {count} sessions · {} focused",
            titles.get(id.as_str()).copied().unwrap_or("Deleted scene"),
            "█".repeat(filled),
            display_duration(seconds)
        )
    }));
    rows
}

pub(super) fn display_duration(seconds: i64) -> String {
    let minutes = seconds.max(0) / 60;
    if minutes < 60 {
        format!("{minutes}m")
    } else {
        format!("{}h {}m", minutes / 60, minutes % 60)
    }
}

impl AppState {
    pub(super) fn current_writing_words(
        &self,
        scene_id: Option<SceneId>,
    ) -> Result<u32, Box<dyn std::error::Error>> {
        if let Some(scene_id) = scene_id {
            if let Some(buffer) = self.editor.get_buffer(&format!("scene:{scene_id}")) {
                return Ok(buffer.word_count(self.word_count_policy_for_scene(Some(scene_id))));
            }
            let text = self.app.load_scene_text(scene_id)?.0;
            return Ok(self.count_words_for_scene(&text, Some(scene_id)));
        }
        let scenes = self.app.list_scenes(false)?;
        let units = self.app.list_content_units(false)?;
        let total = scenes
            .iter()
            .map(|row| u64::from(self.displayed_scene_words(row.scene.id, row.actual_words)))
            .chain(
                units
                    .iter()
                    .map(|unit| u64::from(self.displayed_content_unit_words(unit))),
            )
            .sum::<u64>();
        Ok(total.min(u64::from(u32::MAX)) as u32)
    }
    pub(super) fn count_words_for_project(&mut self, text: &str) -> u32 {
        let challenge_buffer_id = self
            .writing_challenge
            .active()
            .map(|challenge| challenge.buffer_id.clone());
        let challenge_text = challenge_buffer_id
            .and_then(|buffer_id| self.editor.render_data(&buffer_id, true))
            .and_then(|(source, projection)| {
                (source.as_ref() == text)
                    .then(|| projection.map(|projection| projection.text.clone()))
                    .flatten()
            })
            .unwrap_or_else(|| {
                if self.writing_challenge.is_active() {
                    story_document::SemanticDocument::parse(text)
                        .editable_projection()
                        .text
                } else {
                    text.to_owned()
                }
            });
        self.count_words_for_scene(
            &challenge_text,
            self.writing_challenge
                .active()
                .and_then(|challenge| challenge.previous_scene)
                .or_else(|| self.focused_scene_id()),
        )
    }
    pub(super) fn count_words_for_scene(&self, text: &str, scene_id: Option<SceneId>) -> u32 {
        story_core::count_words_with_policy(text, self.word_count_policy_for_scene(scene_id))
    }
    pub(super) fn displayed_scene_words(&self, scene: SceneId, saved_words: u32) -> u32 {
        self.editor
            .get_buffer(&format!("scene:{scene}"))
            .map(|buffer| buffer.word_count(self.word_count_policy_for_scene(Some(scene))))
            .unwrap_or(saved_words)
    }
    pub(super) fn displayed_content_unit_words(
        &self,
        unit: &story_storage::ContentUnitRecord,
    ) -> u32 {
        self.editor
            .get_buffer(&format!("content-unit:{}", unit.id))
            .map(|buffer| buffer.word_count(self.word_count_policy_for_scene(None)))
            .unwrap_or(unit.actual_words)
    }
    pub(super) fn word_count_policy_for_scene(
        &self,
        scene_id: Option<SceneId>,
    ) -> story_core::WordCountPolicy {
        let project = self.app.get_project().ok();
        self.focused_scene_id()
            .filter(|editing| Some(*editing) == scene_id)
            .or(scene_id)
            .and_then(|scene| self.app.effective_scene_word_count_policy(scene).ok())
            .or_else(|| project.map(|project| project.word_count_policy))
            .unwrap_or_default()
    }
}
