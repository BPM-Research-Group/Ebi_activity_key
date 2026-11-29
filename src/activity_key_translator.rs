use intmap::IntMap;

use crate::{Activity, ActivityKey};

/// Allows for the translation between two [ActivityKey]s.
///
/// For instance:
/// ```
/// # use ebi_activity_key::{ActivityKey, ActivityKeyTranslator};
/// let mut key_1 = ActivityKey::default();
/// let a_1 = key_1.label_to_activity("a");
/// let mut key_2 = ActivityKey::default();
/// let a_2 = key_2.label_to_activity("a");
///
/// // the following is invalid and would yield a panic in test mode:
/// // a_1 == a_2;
///
/// let translator = ActivityKeyTranslator::new(&key_1, &mut key_2);
/// assert_eq!(translator.translate_activity(a_1), a_2);
/// ```
///
/// To translate an entire struct, it is preferable to use [crate::TranslateActivityKey::translate_using_activity_key()] if that is supported.
#[derive(Debug, Clone)]
pub struct ActivityKeyTranslator {
    map: IntMap<Activity, Activity>,
}

impl ActivityKeyTranslator {
    /// Creates a translator to translate activities of `from` into `to`.
    pub fn new(from: &ActivityKey, to: &mut ActivityKey) -> Self {
        let mut map = IntMap::default();

        for (label_from, activity_from) in from.iter() {
            let activity_to = to.label_to_activity(label_from);
            map.insert(*activity_from, activity_to);
        }

        Self { map }
    }

    /// Translates a single activity.
    ///
    /// May panic if the [Activity] is not in the translator.
    pub fn translate_activity(&self, activity: Activity) -> Activity {
        *self.map.get(activity).unwrap()
    }

    /// Translates a single activity in-place.
    ///
    /// May panic if the [Activity] is not in the translator.
    pub fn translate_activity_mut(&self, activity: &mut Activity) {
        *activity = *self.map.get(*activity).unwrap();
    }

    /// Translates all activities of a trace.
    ///
    /// May panic if the one of the [Activity]s is not in the translator.
    pub fn translate_trace(&self, trace: &[Activity]) -> Vec<Activity> {
        let mut result = Vec::with_capacity(trace.len());
        for from in trace {
            result.push(*self.map.get(*from).unwrap());
        }
        result
    }

    /// Translate all activities of a trace in-place.
    ///
    /// May panic if the [Activity] is not in the translator.
    pub fn translate_trace_mut(&self, trace: &mut [Activity]) {
        trace
            .iter_mut()
            .for_each(|event| self.translate_activity_mut(event));
    }
}
