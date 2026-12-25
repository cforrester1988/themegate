//! Looks through steps, and the steps inside them, for the names that they set and for the
//! end of a loop.

use crate::core::shopify::steps::Step;

/// Calls `found` with every name that's still set after these steps. The names of loops, `form`
/// and `paginate` end with their tag, so those aren't among them.
pub fn for_each_name_set(steps: &[Step], found: &mut impl FnMut(&str)) {
    for step in steps {
        if let Step::Set { name, .. } | Step::Capture { name, .. } | Step::Count(name) = step {
            found(name);
        }
        for inside in steps_inside(step) {
            for_each_name_set(inside, found);
        }
    }
}

/// Whether one of them can be a `{% break %}` or `{% continue %}` for a loop around them.
pub fn can_leave_loop(steps: &[Step]) -> bool {
    steps.iter().any(|step| match step {
        Step::LeaveLoop => true,
        // The other file can have one.
        Step::Render(tag) => tag.shares_names && !tag.is_in_snippet,
        Step::Loop(a_loop) => can_leave_loop(&a_loop.when_empty),
        _ => steps_inside(step).into_iter().any(can_leave_loop),
    })
}

fn steps_inside(step: &Step) -> Vec<&[Step]> {
    match step {
        Step::Capture { body, .. } | Step::WithObject { body, .. } => vec![body],
        Step::Loop(a_loop) => vec![&a_loop.body, &a_loop.when_empty],
        Step::Branches { branches, .. } => branches.iter().map(Vec::as_slice).collect(),
        Step::Read { .. } | Step::ReadInSnippet(_) | Step::Compare(_) | Step::Set { .. } => {
            Vec::new()
        }
        Step::Print(_) | Step::Count(_) | Step::LeaveLoop | Step::Render(_) => Vec::new(),
    }
}
