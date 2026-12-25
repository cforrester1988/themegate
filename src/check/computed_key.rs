//! Judges a read with a key that can be several known texts, such as `x[size]`, by judging
//! each of them.

use crate::check::own_check::Verdict;
use crate::core::model::typing::property_reads::PropertyRead;

const MAY_NOT_OCCUR: &str =
    "one of the texts that the key can be doesn't exist, and it isn't sure that it's ever used";

/// More of them would hide the rest of the message.
const MOST_NAMED: usize = 10;

/// What `judge` says of the read, or of each of the reads that it stands for. Nothing when the
/// check has nothing to do with it.
pub fn judge_read(
    read: &PropertyRead,
    judge: impl Fn(&PropertyRead) -> Option<Verdict>,
) -> Option<Verdict> {
    let Some(by_text) = &read.by_text else {
        return judge(read);
    };
    let mut wrong_keys = Vec::new();
    let mut first_mistake = None;
    let mut unchecked = None;
    let mut is_looked_at = false;
    for one in &by_text.reads {
        match judge(one) {
            None => continue,
            Some(Verdict::Fine) => {}
            Some(Verdict::Unchecked(reason)) => unchecked = unchecked.or(Some(reason)),
            Some(Verdict::Mistake { message, hint }) => {
                wrong_keys.extend(one.key.name.clone());
                first_mistake = first_mistake.or(Some((message, hint)));
            }
        }
        is_looked_at = true;
    }
    match (first_mistake, unchecked) {
        (Some((message, hint)), _) if by_text.each_occurs => Some(Verdict::Mistake {
            message: format!("{message} {}", describe_keys(&wrong_keys)),
            hint,
        }),
        (Some(_), _) => Some(Verdict::Unchecked(MAY_NOT_OCCUR)),
        (None, Some(reason)) => Some(Verdict::Unchecked(reason)),
        (None, None) => is_looked_at.then_some(Verdict::Fine),
    }
}

/// The message is about the first one, which the code doesn't have in the place of the read.
fn describe_keys(wrong: &[String]) -> String {
    let mut names = Vec::new();
    for name in wrong.iter().take(MOST_NAMED) {
        names.push(format!("`{name}`"));
    }
    let Some((first, others)) = names.split_first() else {
        return String::new();
    };
    if others.is_empty() {
        return format!("The key in the brackets can be {first}.");
    }
    let more = match wrong.len() - names.len() {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    format!(
        "The key in the brackets can be {first}, and the same goes for {}{more}.",
        others.join(", ")
    )
}
