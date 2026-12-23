//! Serde helpers for a format that may change: a value of an unexpected type becomes
//! the default instead of an error, so one odd field does not lose the whole line.

use std::borrow::Cow;
use std::fmt;
use std::marker::PhantomData;

use serde::de::value::MapAccessDeserializer;
use serde::de::{Deserialize, Deserializer, Error, IgnoredAny, MapAccess, SeqAccess, Visitor};

/// A value built from whatever JSON holds; what a type does not expect is ignored.
pub trait Take<'de>: Sized + Default {
    fn text(_text: &str) -> Self {
        Self::default()
    }

    fn borrowed(text: &'de str) -> Self {
        Self::text(text)
    }

    fn flag(_flag: bool) -> Self {
        Self::default()
    }

    fn number(_number: u64) -> Self {
        Self::default()
    }

    fn list<A: SeqAccess<'de>>(mut list: A) -> Result<Self, A::Error> {
        while list.next_element::<IgnoredAny>()?.is_some() {}
        Ok(Self::default())
    }

    fn map<A: MapAccess<'de>>(mut map: A) -> Result<Self, A::Error> {
        while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
        Ok(Self::default())
    }
}

struct Any<T>(PhantomData<T>);

impl<'de, T: Take<'de>> Visitor<'de> for Any<T> {
    type Value = T;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("any value")
    }

    fn visit_bool<E: Error>(self, v: bool) -> Result<T, E> {
        Ok(T::flag(v))
    }

    fn visit_u64<E: Error>(self, v: u64) -> Result<T, E> {
        Ok(T::number(v))
    }

    fn visit_i64<E: Error>(self, _: i64) -> Result<T, E> {
        Ok(T::default())
    }

    fn visit_f64<E: Error>(self, _: f64) -> Result<T, E> {
        Ok(T::default())
    }

    fn visit_unit<E: Error>(self) -> Result<T, E> {
        Ok(T::default())
    }

    fn visit_str<E: Error>(self, v: &str) -> Result<T, E> {
        Ok(T::text(v))
    }

    fn visit_borrowed_str<E: Error>(self, v: &'de str) -> Result<T, E> {
        Ok(T::borrowed(v))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, list: A) -> Result<T, A::Error> {
        T::list(list)
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<T, A::Error> {
        T::map(map)
    }
}

pub fn take<'de, D: Deserializer<'de>, T: Take<'de>>(d: D) -> Result<T, D::Error> {
    d.deserialize_any(Any(PhantomData))
}

/// A string; anything else reads as an empty one.
#[derive(Debug, Default)]
pub struct Text<'a>(pub Cow<'a, str>);

impl Text<'_> {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn non_empty(&self) -> Option<&str> {
        Some(self.as_str()).filter(|t| !t.is_empty())
    }
}

impl<'de: 'a, 'a> Take<'de> for Text<'a> {
    fn text(text: &str) -> Self {
        Text(Cow::Owned(text.to_owned()))
    }

    fn borrowed(text: &'de str) -> Self {
        Text(Cow::Borrowed(text))
    }
}

impl<'de: 'a, 'a> Deserialize<'de> for Text<'a> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        take(d)
    }
}

/// `true`; anything else is `false`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Flag(pub bool);

impl Take<'_> for Flag {
    fn flag(flag: bool) -> Self {
        Flag(flag)
    }
}

impl<'de> Deserialize<'de> for Flag {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        take(d)
    }
}

/// A whole number; anything else is zero.
#[derive(Clone, Copy, Debug, Default)]
pub struct Count(pub u64);

impl Take<'_> for Count {
    fn number(number: u64) -> Self {
        Count(number)
    }
}

impl<'de> Deserialize<'de> for Count {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        take(d)
    }
}

/// An object; anything else reads as an empty one.
#[derive(Debug, Default)]
pub struct Loose<T>(pub T);

impl<'de, T: Deserialize<'de> + Default> Take<'de> for Loose<T> {
    fn map<A: MapAccess<'de>>(map: A) -> Result<Self, A::Error> {
        T::deserialize(MapAccessDeserializer::new(map)).map(Loose)
    }
}

impl<'de, T: Deserialize<'de> + Default> Deserialize<'de> for Loose<T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        take(d)
    }
}
