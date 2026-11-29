use crate::{ActivityKey, TranslateActivityKey};

/// A trait that provides access to an [ActivityKey].
#[cfg(any(test, doctest, feature = "testactivities"))]
pub trait HasActivityKey: TranslateActivityKey + TestActivityKey {
    /// Obtain a reference to the [ActivityKey] of this struct.
    fn activity_key(&self) -> &ActivityKey;

    /// Obtain a mutable reference to the [ActivityKey] of this struct.
    fn activity_key_mut(&mut self) -> &mut ActivityKey;
}

/// A trait that provides access to an [ActivityKey].
#[cfg(not(any(test, doctest, feature = "testactivities")))]
pub trait HasActivityKey: TranslateActivityKey {
    /// Obtain a reference to the [ActivityKey] of this struct.
    fn activity_key(&self) -> &ActivityKey;

    /// Obtain a mutable reference to the [ActivityKey] of this struct.
    fn activity_key_mut(&mut self) -> &mut ActivityKey;
}

#[cfg(any(test, doctest, feature = "testactivities"))]
/// Implementing this trait signals that the struct supports testing whether it contains only [Activitiy]-s from its [ActivityKey].
pub trait TestActivityKey {
    /// The implementation should call self.activity_key().assert_activity_is_of_key() on each activity contained in the object.
    fn test_activity_key(&self);
}
