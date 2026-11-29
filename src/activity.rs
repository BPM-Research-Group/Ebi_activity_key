use intmap::IntKey;
use std::{
    cmp::Ordering,
    fmt::{Debug, Display, Formatter},
    hash::Hash,
};

/// An activity is a process execution step.
///
/// Typically, it is obtained from an [crate::ActivityKey], which holds the label of the activity:
/// ```
/// # use ebi_activity_key::{Activity, ActivityKey};
/// let mut key = ActivityKey::default();
/// let a: Activity = key.label_to_activity("a");
/// ```
///
/// An activity compiles in release mode to a usize.
/// In test mode, it also carries an identifier of its [crate::ActivityKey] for verification purposes.
#[derive(Clone, Copy)]
pub struct Activity {
    /// The identifier of the activity.
    pub(crate) id: usize,
    #[cfg(any(test, doctest, feature = "testactivities"))]
    pub(crate) activity_key_uuid: uuid::Uuid, //In testing, an uuid is kept of the activity key.
}

impl Eq for Activity {}

impl PartialEq for Activity {
    /// Returns whether two activities are equal.
    ///
    /// In test mode, will panic if the activities are from different [crate::ActivityKey]s.
    ///
    /// For instance:
    /// ```
    /// # pub use ebi_activity_key::ActivityKey;
    /// let mut key1 = ActivityKey::default();
    /// let a1 = key1.label_to_activity("a");
    /// let mut key2 = ActivityKey::default();
    /// let a2 = key2.label_to_activity("a");
    ///
    /// // this should fail in test mode
    /// // a1 == a2;
    /// ```
    fn eq(&self, other: &Self) -> bool {
        #[cfg(any(test, doctest, feature = "testactivities"))]
        if self.activity_key_uuid != other.activity_key_uuid {
            panic!("Cannot compare activities of different activity keys.");
        }

        self.id == other.id
    }
}

impl PartialEq<usize> for Activity {
    /// Compare an Activity to a usize, which is the case if the id of the Activity is the usize.
    fn eq(&self, other: &usize) -> bool {
        &self.id == other
    }
}

impl Hash for Activity {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

impl Display for Activity {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "ac{}", self.id)
    }
}

impl Debug for Activity {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "ac{}", self.id)
    }
}

impl PartialOrd for Activity {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialOrd<usize> for Activity {
    fn partial_cmp(&self, other: &usize) -> Option<Ordering> {
        self.id.partial_cmp(other)
    }
}

impl Ord for Activity {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        #[cfg(any(test, doctest, feature = "testactivities"))]
        assert!(
            self.activity_key_uuid == other.activity_key_uuid,
            "cannot compare activities of different activity keys"
        );

        self.id.cmp(&other.id)
    }
}

impl IntKey for Activity {
    type Int = usize;

    const PRIME: Self::Int = usize::PRIME;

    fn into_int(self) -> Self::Int {
        self.id
    }
}
