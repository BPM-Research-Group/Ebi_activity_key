use crate::{Activity, ActivityKey};

/// Allows for the translation between two [ActivityKey]s.
///
/// For instance:
/// ```
/// # use ebi_activity_key::{ActivityKey, ActivityKeyTranslator};
/// let mut key_1 = ActivityKey::default();
/// let a_1 = key_1.process_activity("a");
/// let mut key_2 = ActivityKey::default();
/// let a_2 = key_2.process_activity("a");
///
/// // the following is invalid and would yield a panic in test mode:
/// // a_1 == a_2;
///
/// let translator = ActivityKeyTranslator::new(&key_1, &mut key_2);
/// assert_eq!(translator.translate_activity(&a_1), a_2);
/// ```
///
/// To translate an entire struct, it is preferable to use [crate::TranslateActivityKey::translate_using_activity_key()] if that is supported.
pub struct ActivityKeyTranslator {
    from2to: Vec<Activity>,
}

impl ActivityKeyTranslator {
    /// Creates a translator to translate activities of `from` into `to`.
    pub fn new(from: &ActivityKey, to: &mut ActivityKey) -> Self {
        let mut from2to = vec![];

        for label_from in from.labels() {
            let index_to = to.process_activity(label_from);
            from2to.push(index_to);
        }

        Self { from2to }
    }

    /// Translates a single activity.
    pub fn translate_activity(&self, activity: &Activity) -> Activity {
        self.from2to[activity.id]
    }

    /// Translates a single activity in-place.
    pub fn translate_activity_mut(&self, activity: &mut Activity) {
        *activity = self.from2to[activity.id]
    }

    /// Translates all activities of a trace.
    pub fn translate_trace(&self, trace: &[Activity]) -> Vec<Activity> {
        let mut result = Vec::with_capacity(trace.len());
        for from in trace {
            result.push(self.from2to[from.id]);
        }
        result
    }

    /// Translate all activities of a trace in-place.
    pub fn translate_trace_mut(&self, trace: &mut [Activity]) {
        trace
            .iter_mut()
            .for_each(|event| *event = self.translate_activity(event));
    }
}
