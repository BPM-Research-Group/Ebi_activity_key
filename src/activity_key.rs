use crate::Activity;
use fnv::FnvBuildHasher;
use std::{
    borrow::Borrow,
    collections::{
        HashMap, HashSet,
        hash_map::{Entry, Iter},
    },
    fmt::{Debug, Display},
};

#[derive(Clone, Debug)]
/// An ActivityKey provides a map String -> Activity, which compiles to a usize in release mode.
/// There are automated tests in place to ensure an Activity is never interacting with an ActivityKey it does not belong to.
/// ActivityKeys are assumed to reflect the model: each Activity in the ActivityKey should appear in the object, and
/// each Activity in an object should appear in its ActivityKey.
pub struct ActivityKey {
    name2activity: HashMap<String, Activity, FnvBuildHasher>,
    activity2name: Vec<String>,
    next_index: usize,

    #[cfg(any(test, doctest, feature = "testactivities"))]
    uuid: uuid::Uuid,
}

impl Default for ActivityKey {
    #[cfg(any(test, doctest, feature = "testactivities"))]
    fn default() -> Self {
        Self {
            name2activity: HashMap::default(),
            activity2name: vec![],
            next_index: 0,
            uuid: uuid::Uuid::new_v4(),
        }
    }

    #[cfg(not(any(test, doctest, feature = "testactivities")))]
    fn default() -> Self {
        Self {
            name2activity: HashMap::default(),
            activity2name: vec![],
            next_index: 0,
        }
    }
}

impl<'a> ActivityKey {
    /// Returns the number of activities in the key.
    pub fn len(&self) -> usize {
        self.name2activity.len()
    }

    /// Returns whether there are no activities in the key.
    pub fn is_empty(&self) -> bool {
        self.name2activity.is_empty()
    }

    /// Returns the activities in the key.
    pub fn activities(&self) -> impl Iterator<Item = &Activity> {
        self.name2activity.values()
    }

    /// Returns the activity labels in the key.
    pub fn labels(&self) -> impl Iterator<Item = &String> {
        self.name2activity.keys()
    }

    /// Returns an iterator over the labels and activities.
    pub fn iter(&self) -> Iter<'_, String, Activity> {
        self.name2activity.iter()
    }

    /// Turns a trace of [String]s into a trace of activities.
    #[cfg(any(test, doctest, feature = "testactivities"))]
    pub fn process_trace(&mut self, trace: &[String]) -> Vec<Activity> {
        let mut result = vec![];
        for activity in trace {
            match self.name2activity.get(activity) {
                Some(index) => result.push(*index),
                None => {
                    let index = Activity {
                        id: self.next_index,
                        activity_key_uuid: self.uuid,
                    };
                    result.push(index);
                    self.activity2name.push(activity.clone());
                    self.name2activity.insert(activity.clone(), index);
                    self.next_index += 1;
                }
            }
        }
        result
    }

    /// Turns a trace of [String]s into a trace of activities.
    #[cfg(not(any(test, doctest, feature = "testactivities")))]
    pub fn process_trace(&mut self, trace: &[String]) -> Vec<Activity> {
        let mut result = vec![];
        for activity in trace {
            match self.name2activity.get(activity) {
                Some(index) => result.push(*index),
                None => {
                    let index = Activity {
                        id: self.next_index,
                    };
                    result.push(index);
                    self.activity2name.push(activity.clone());
                    self.name2activity.insert(activity.clone(), index);
                    self.next_index += 1;
                }
            }
        }
        result
    }

    /// Turns a trace of [str]s into a trace of activities.
    #[cfg(any(test, doctest, feature = "testactivities"))]
    pub fn process_trace_ref(&mut self, trace: &[&str]) -> Vec<Activity> {
        let mut result = vec![];
        for label in trace {
            match self.name2activity.get(*label) {
                Some(index) => result.push(*index),
                None => {
                    let index = Activity {
                        id: self.next_index,
                        activity_key_uuid: self.uuid,
                    };
                    result.push(index);
                    self.activity2name.push(label.to_string());
                    self.name2activity.insert(label.to_string(), index);
                    self.next_index += 1;
                }
            }
        }
        result
    }

    /// Turns a trace of [str]s into a trace of activities.
    #[cfg(not(any(test, doctest, feature = "testactivities")))]
    pub fn process_trace_ref(&mut self, trace: &Vec<&str>) -> Vec<Activity> {
        let mut result = vec![];
        for label in trace {
            match self.name2activity.get(*label) {
                Some(index) => result.push(*index),
                None => {
                    let index = Activity {
                        id: self.next_index,
                    };
                    result.push(index);
                    self.activity2name.push(label.to_string());
                    self.name2activity.insert(label.to_string(), index);
                    self.next_index += 1;
                }
            }
        }
        result
    }

    /// Returns the label of an activity.
    ///
    /// May panic if the activity is not in the key.
    #[cfg(any(test, doctest, feature = "testactivities"))]
    pub fn activity_to_label(&self, activity: &Activity) -> &str {
        assert!(
            self.uuid == activity.activity_key_uuid,
            "cannot get activity label of activity of different activity key"
        );
        &self.activity2name[activity.id]
    }

    /// Returns the label of an activity.
    ///
    /// May panic if the activity is not in the key.
    #[cfg(not(any(test, feature = "testactivities")))]
    pub fn activity_to_label(&self, activity: &Activity) -> &str {
        &self.activity2name[activity.id]
    }

    /// Transforms a label into an [Activity], and adds it to the key if necessary.
    #[cfg(any(test, doctest, feature = "testactivities"))]
    pub fn label_to_activity(&mut self, activity: &str) -> Activity {
        match self.name2activity.get(activity) {
            Some(index) => *index,
            None => {
                let result = Activity {
                    id: self.next_index,
                    activity_key_uuid: self.uuid,
                };
                self.activity2name.push(activity.to_string());
                self.name2activity.insert(activity.to_string(), result);
                self.next_index += 1;
                result
            }
        }
    }

    /// Transforms a label into an [Activity], and adds it to the key if necessary.
    #[cfg(not(any(test, doctest, feature = "testactivities")))]
    pub fn label_to_activity(&mut self, activity: &str) -> Activity {
        match self.name2activity.get(activity) {
            Some(index) => *index,
            None => {
                let result = Activity {
                    id: self.next_index,
                };
                self.activity2name.push(activity.to_string());
                self.name2activity.insert(activity.to_string(), result);
                self.next_index += 1;
                result
            }
        }
    }

    /// Attempts to transform a label into an [Activity], and returns None if it is not in the key.
    pub fn try_label_to_activity(&self, activity: &str) -> Option<Activity> {
        self.name2activity.get(activity).copied()
    }

    /// Given an id of an [Activity] in the map, returns the [Activity].
    ///
    /// The result is unspecified if the [Activity] is not in the map.
    #[cfg(any(test, doctest, feature = "testactivities"))]
    pub fn id_to_activity(&self, activity_id: usize) -> Activity {
        Activity {
            id: activity_id,
            activity_key_uuid: self.uuid,
        }
    }

    /// Given a usize identifier of an [Activity] in the map, returns the Activity.
    #[cfg(not(any(test, doctest, feature = "testactivities")))]
    pub fn id_to_activity(&self, activity_id: usize) -> Activity {
        Activity { id: activity_id }
    }

    /// Returns the usize identifier of an [Activity].
    ///
    /// In test mode, may panic if the [Activity] belongs to a different [ActivityKey];
    pub fn activity_to_id(&self, activity: impl Borrow<Activity>) -> usize {
        #[cfg(any(test, doctest, feature = "testactivities"))]
        if activity.borrow().activity_key_uuid != self.uuid {
            panic!("Activity does not belong to this ActivityKey.");
        }

        activity.borrow().id
    }

    /// Given a trace of activities, returns a trace of activity labels.
    ///
    /// May panic if the trace contains [Activity]s that are not in the key.
    #[deprecated(note = "Use `trace_to_trace_of_labels` instead.")]
    pub fn deprocess_trace(&self, trace: &[Activity]) -> Vec<&str> {
        trace
            .iter()
            .map(|activity| self.activity_to_label(activity))
            .collect()
    }

    /// Given a trace of [Activity]s, returns a trace of activity labels.
    ///
    /// May panic if the trace contains [Activity]s that are not in the key.
    pub fn trace_to_trace_of_labels(&self, trace: &[Activity]) -> Vec<&str> {
        trace
            .iter()
            .map(|activity| self.activity_to_label(activity))
            .collect()
    }

    /// Given a set of traces of [Activity]s, returns a set of traces of activity labels.
    ///
    /// May panic if the trace contains [Activity]s that are not in the key.
    #[deprecated(note = "Use `set_of_traces_to_set_of_label_traces` instead.")]
    pub fn deprocess_set(&'a self, set: &HashSet<Vec<Activity>>) -> HashSet<Vec<&'a str>> {
        set.iter()
            .map(|trace| self.trace_to_trace_of_labels(trace))
            .collect()
    }

    /// Given a set of traces of [Activity]s, returns a set of traces of activity labels.
    ///
    /// May panic if the trace contains [Activity]s that are not in the key.
    pub fn set_of_traces_to_set_of_label_traces(
        &'a self,
        set: &HashSet<Vec<Activity>>,
    ) -> HashSet<Vec<&'a str>> {
        set.iter()
            .map(|trace| self.trace_to_trace_of_labels(trace))
            .collect()
    }

    /// Replaces an activity label with the given label, and returns the old label.
    ///
    /// Return an error if the activity was not yet in the key, or if the new label is already in the key.
    /// May panic in test mode if the activity is not from this key.
    ///
    /// The [ActivityKey] remains untouched if an error is returned.
    pub fn replace_label(
        &mut self,
        activity: Activity,
        mut label: String,
    ) -> Result<String, String> {
        #[cfg(any(test, doctest, feature = "testactivities"))]
        assert!(
            self.uuid == activity.activity_key_uuid,
            "Activity is of a different activity key."
        );

        //check whether the activity was defined
        if activity.id >= self.len() {
            return Err(format!(
                "Activity {} does not exist in this key.",
                activity.id
            ));
        }

        //check that the new label was not in the key yet, and add it if not.
        match self.name2activity.entry(label.clone()) {
            Entry::Occupied(entry) => {
                return Err(format!(
                    "Label `{}` was already in the ActivityKey.",
                    entry.key()
                ));
            }
            Entry::Vacant(vacant_entry) => {
                vacant_entry.insert(activity);
            }
        }

        //remove the old label
        self.name2activity.remove(&self.activity2name[activity.id]);

        //swap the old and the new new label in the activity -> name map.
        std::mem::swap(&mut self.activity2name[activity.id], &mut label);

        //return the old label
        Ok(label)
    }

    /// Verify that an [Activity] belongs to this key.
    #[cfg(any(test, doctest, feature = "testactivities"))]
    pub fn assert_activity_is_of_key(&self, activity: &Activity) {
        assert!(
            self.uuid == activity.activity_key_uuid,
            "activity does not belong to a different activity key"
        );
    }
}

impl Display for ActivityKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, label) in self.activity2name.iter().enumerate() {
            write!(f, "ac{}: {}, ", i, label)?;
        }
        write!(f, "")
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::ActivityKey;

    #[test]
    #[should_panic(expected = "cannot get activity label of activity of different activity key")]
    fn activity_key_process() {
        let key1 = ActivityKey::default();
        let mut key2 = ActivityKey::default();
        let a2 = key2.label_to_activity("a");
        key1.activity_to_label(&a2);
    }

    #[test]
    #[should_panic(expected = "Cannot compare activities of different activity keys.")]
    fn activity_key_equal() {
        let mut key1 = ActivityKey::default();
        let mut key2 = ActivityKey::default();
        let a1 = key1.label_to_activity("a");
        let a2 = key2.label_to_activity("a");
        let _ = a1 == a2;
    }

    #[test]
    fn activity_key() {
        let mut activity_key = ActivityKey::default();
        let a = activity_key.label_to_activity("a");
        let b = activity_key.label_to_activity("b");

        assert!(a < b);
        assert!(a < 1);
        let _ = a.eq(&0);
        let _ = format!("{:?}", a);
        assert!(a <= b);
        assert!(a.cmp(&b).is_lt());

        let trace = activity_key.process_trace_ref(&vec!["a", "b", "c"]);
        let mut set = HashSet::new();
        set.insert(trace);
        activity_key.set_of_traces_to_set_of_label_traces(&set);
        activity_key.to_string();
    }

    #[test]
    #[should_panic]
    fn activity_key_ord() {
        let mut activity_key1 = ActivityKey::default();
        let mut activity_key2 = ActivityKey::default();
        let a1 = activity_key1.label_to_activity("a");
        let a2 = activity_key2.label_to_activity("a");
        let _ = a1.cmp(&a2);
    }

    #[test]
    #[should_panic]
    fn activity_key_partial_ord() {
        let mut activity_key1 = ActivityKey::default();
        let mut activity_key2 = ActivityKey::default();
        let a1 = activity_key1.label_to_activity("a");
        let a2 = activity_key2.label_to_activity("a");
        let _ = a1.partial_cmp(&a2);
    }

    #[test]
    fn replace_label() {
        let mut key = ActivityKey::default();
        let a = key.label_to_activity("a");

        key.replace_label(a, "b".to_string()).unwrap();

        assert_eq!(key.labels().collect::<Vec<_>>(), vec!["b"]);
    }
}
