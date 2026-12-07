use alloc::borrow::Cow;
use core::fmt;
use core::str::FromStr;

const BASE62_ALPHABET: &[u8; 62] =
    b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

const NUM_DIGITS_AFTER_KIND: usize = 21;

pub type AccountId = ResourceId<{ ResourceIdKind::Account as u8 }>;
pub type AnyoneId = ResourceId<{ ResourceIdKind::Anyone as u8 }>;
pub type CacheId = ResourceId<{ ResourceIdKind::Cache as u8 }>;
pub type CiBindingId = ResourceId<{ ResourceIdKind::CiBinding as u8 }>;
pub type IdentityId = ResourceId<{ ResourceIdKind::Identity as u8 }>;
pub type InvoiceId = ResourceId<{ ResourceIdKind::Invoice as u8 }>;
pub type PaymentMethodId = ResourceId<{ ResourceIdKind::PaymentMethod as u8 }>;
pub type RobotId = ResourceId<{ ResourceIdKind::Robot as u8 }>;
pub type RobotTokenId = ResourceId<{ ResourceIdKind::RobotToken as u8 }>;
pub type SessionId = ResourceId<{ ResourceIdKind::Session as u8 }>;
pub type UserId = ResourceId<{ ResourceIdKind::User as u8 }>;
pub type UserTokenId = ResourceId<{ ResourceIdKind::UserToken as u8 }>;

// TODO: make `KIND` a `ResourceIdKind` once `adt_const_params` is stable
// (https://github.com/rust-lang/rust/issues/95174).
#[derive(Copy, Clone, PartialEq, Eq, Hash)]
pub struct ResourceId<const KIND: u8>([u8; 15]);

#[derive(Copy, Clone, PartialEq, Eq, Hash)]
pub struct AnyResourceId {
    kind: ResourceIdKind,
    random: [u8; 15],
}

/// The error returned when converting bytes that aren't an ID of the expected
/// kind.
#[derive(Debug, Copy, Clone, PartialEq, Eq, derive_more::Display)]
#[display("the bytes are an ID of another kind")]
pub struct ResourceIdFromBytesError;

/// The error returned when converting an [`AnyResourceId`] whose kind isn't the
/// expected one.
#[derive(Debug, Copy, Clone, PartialEq, Eq, derive_more::Display)]
#[display("the ID is of another kind")]
pub struct ResourceIdKindMismatchError;

/// The error returned when parsing text that isn't an ID of the expected kind.
#[derive(Debug, Copy, Clone, PartialEq, Eq, derive_more::Display)]
#[display("invalid ID")]
pub struct ResourceIdFromStrError;

// Each kind's u8 repr is the first base62 digit of its IDs' text form, so it
// must never change, be reused after the kind is removed, or be >= 62.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ResourceIdKind {
    User = 0,
    Account = 1,
    Cache = 2,
    RobotToken = 3,
    UserToken = 4,
    Anyone = 5,
    Robot = 6,
    CiBinding = 7,
    Invoice = 8,
    Session = 9,
    Identity = 10,
    PaymentMethod = 11,
}

impl<const KIND: u8> ResourceId<KIND> {
    const ID_KIND: ResourceIdKind = match ResourceIdKind::from_repr(KIND) {
        Some(kind) => kind,
        None => panic!("invalid repr"),
    };

    #[inline]
    pub const fn from_bytes(
        bytes: [u8; 16],
    ) -> Result<Self, ResourceIdFromBytesError> {
        match bytes {
            [kind, random @ ..] if kind == Self::ID_KIND as u8 => {
                Ok(Self(random))
            },
            _ => Err(ResourceIdFromBytesError),
        }
    }

    #[inline]
    pub const fn new(random: [u8; 15]) -> Self {
        Self(random)
    }

    #[inline]
    pub const fn to_bytes(self) -> [u8; 16] {
        let mut bytes = [Self::ID_KIND as u8; 16];
        bytes.split_at_mut(1).1.copy_from_slice(&self.0);
        bytes
    }
}

impl AnyResourceId {
    #[inline]
    pub const fn from_bytes(
        bytes: [u8; 16],
    ) -> Result<Self, ResourceIdFromBytesError> {
        let [kind, random @ ..] = bytes;
        match ResourceIdKind::from_repr(kind) {
            Some(kind) => Ok(Self { kind, random }),
            None => Err(ResourceIdFromBytesError),
        }
    }

    #[inline]
    pub const fn kind(self) -> ResourceIdKind {
        self.kind
    }

    #[inline]
    pub const fn to_bytes(self) -> [u8; 16] {
        let mut bytes = [self.kind as u8; 16];
        bytes.split_at_mut(1).1.copy_from_slice(&self.random);
        bytes
    }
}

impl ResourceIdKind {
    const ALL: [Self; 12] = [
        Self::User,
        Self::Account,
        Self::Cache,
        Self::RobotToken,
        Self::UserToken,
        Self::Anyone,
        Self::Robot,
        Self::CiBinding,
        Self::Invoice,
        Self::Session,
        Self::Identity,
        Self::PaymentMethod,
    ];

    const fn from_repr(repr: u8) -> Option<Self> {
        let mut idx = 0;
        while idx < Self::ALL.len() {
            if Self::ALL[idx] as u8 == repr {
                return Some(Self::ALL[idx]);
            }
            idx += 1;
        }
        None
    }
}

impl<const KIND: u8> fmt::Debug for ResourceId<KIND> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple(resource_id_typename(Self::ID_KIND))
            .field(&format_args!("{self}"))
            .finish()
    }
}

impl fmt::Debug for AnyResourceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple(resource_id_typename(self.kind))
            .field(&format_args!("{self}"))
            .finish()
    }
}

impl<const KIND: u8> fmt::Display for ResourceId<KIND> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_id(Self::ID_KIND, &self.0, f)
    }
}

impl fmt::Display for AnyResourceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_id(self.kind, &self.random, f)
    }
}

impl<const KIND: u8> FromStr for ResourceId<KIND> {
    type Err = ResourceIdFromStrError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match parse_id(s)? {
            (kind, random) if kind == Self::ID_KIND => Ok(Self(random)),
            _ => Err(ResourceIdFromStrError),
        }
    }
}

impl FromStr for AnyResourceId {
    type Err = ResourceIdFromStrError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        parse_id(s).map(|(kind, random)| Self { kind, random })
    }
}

impl<const KIND: u8> From<ResourceId<KIND>> for AnyResourceId {
    #[inline]
    fn from(id: ResourceId<KIND>) -> Self {
        Self { kind: ResourceId::<KIND>::ID_KIND, random: id.0 }
    }
}

impl<const KIND: u8> TryFrom<AnyResourceId> for ResourceId<KIND> {
    type Error = ResourceIdKindMismatchError;

    #[inline]
    fn try_from(id: AnyResourceId) -> Result<Self, Self::Error> {
        if id.kind == Self::ID_KIND {
            Ok(Self(id.random))
        } else {
            Err(ResourceIdKindMismatchError)
        }
    }
}

impl<const KIND: u8> serde::Serialize for ResourceId<KIND> {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl serde::Serialize for AnyResourceId {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de, const KIND: u8> serde::Deserialize<'de> for ResourceId<KIND> {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Self, D::Error> {
        AnyResourceId::deserialize(deserializer)?
            .try_into()
            .map_err(serde::de::Error::custom)
    }
}

impl<'de> serde::Deserialize<'de> for AnyResourceId {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Self, D::Error> {
        struct Visitor;

        impl serde::de::Visitor<'_> for Visitor {
            type Value = AnyResourceId;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("an ID")
            }

            fn visit_str<E: serde::de::Error>(
                self,
                s: &str,
            ) -> Result<Self::Value, E> {
                s.parse().map_err(E::custom)
            }
        }

        deserializer.deserialize_str(Visitor)
    }
}

impl<const KIND: u8> schemars::JsonSchema for ResourceId<KIND> {
    fn schema_name() -> Cow<'static, str> {
        resource_id_typename(Self::ID_KIND).into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let kind = char::from(BASE62_ALPHABET[Self::ID_KIND as usize]);
        schemars::json_schema!({
            "type": "string",
            "pattern": format!("^{kind}[0-9A-Za-z]{{21}}$"),
        })
    }
}

impl schemars::JsonSchema for AnyResourceId {
    fn schema_name() -> Cow<'static, str> {
        "AnyResourceId".into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "string",
            "pattern": "^[0-9A-Za-z]{22}$",
        })
    }
}

impl core::error::Error for ResourceIdFromBytesError {}

impl core::error::Error for ResourceIdFromStrError {}

impl core::error::Error for ResourceIdKindMismatchError {}

fn resource_id_typename(kind: ResourceIdKind) -> &'static str {
    match kind {
        ResourceIdKind::User => "UserId",
        ResourceIdKind::Account => "AccountId",
        ResourceIdKind::Cache => "CacheId",
        ResourceIdKind::RobotToken => "RobotTokenId",
        ResourceIdKind::UserToken => "UserTokenId",
        ResourceIdKind::Robot => "RobotId",
        ResourceIdKind::CiBinding => "CiBindingId",
        ResourceIdKind::Invoice => "InvoiceId",
        ResourceIdKind::Session => "SessionId",
        ResourceIdKind::Identity => "IdentityId",
        ResourceIdKind::PaymentMethod => "PaymentMethodId",
        ResourceIdKind::Anyone => "AnyoneId",
    }
}

fn write_id(
    kind: ResourceIdKind,
    random: &[u8; 15],
    f: &mut fmt::Formatter<'_>,
) -> fmt::Result {
    let mut padded = [0; 16];
    padded[1..].copy_from_slice(random);
    let mut number = u128::from_be_bytes(padded);

    let mut digits = [0; 1 + NUM_DIGITS_AFTER_KIND];
    digits[0] = BASE62_ALPHABET[kind as usize];

    for digit in digits[1..].iter_mut().rev() {
        *digit = BASE62_ALPHABET[(number % 62) as usize];
        number /= 62;
    }

    f.write_str(str::from_utf8(&digits).expect("digits are ASCII"))
}

fn parse_id(
    s: &str,
) -> Result<(ResourceIdKind, [u8; 15]), ResourceIdFromStrError> {
    let mut bytes = s.bytes();

    let kind = bytes
        .next()
        .and_then(|digit| BASE62_ALPHABET.iter().position(|&c| c == digit))
        .and_then(|repr| ResourceIdKind::from_repr(repr as u8))
        .ok_or(ResourceIdFromStrError)?;

    if bytes.len() != NUM_DIGITS_AFTER_KIND {
        return Err(ResourceIdFromStrError);
    }

    let mut number = 0u128;

    for digit in bytes {
        let value = BASE62_ALPHABET
            .iter()
            .position(|&c| c == digit)
            .ok_or(ResourceIdFromStrError)?;

        number = number * 62 + value as u128;
    }

    // The digits can encode numbers that don't fit in 15 bytes.
    if number >> 120 != 0 {
        return Err(ResourceIdFromStrError);
    }

    let [_, random @ ..] = number.to_be_bytes();
    Ok((kind, random))
}

#[cfg(test)]
mod tests {
    use alloc::format;
    use alloc::string::ToString;

    use super::*;

    #[test]
    fn display_from_str_roundtrip() {
        for random in [[0; 15], [0xff; 15], *b"0123456789abcde"] {
            let id = AccountId::new(random);
            let text = id.to_string();
            assert_eq!(text.len(), 1 + NUM_DIGITS_AFTER_KIND, "{text}");
            assert!(text.starts_with('1'), "{text}");
            assert_eq!(text.parse::<AccountId>(), Ok(id), "{text}");
        }
    }

    #[test]
    fn bytes_roundtrip() {
        let id = AccountId::new(*b"0123456789abcde");
        let bytes = id.to_bytes();
        assert_eq!(bytes[0], 1);
        assert_eq!(AccountId::from_bytes(bytes), Ok(id));
        assert_eq!(UserId::from_bytes(bytes), Err(ResourceIdFromBytesError));
    }

    #[test]
    fn display_pads_with_zeros() {
        assert_eq!(
            AccountId::new([0; 15]).to_string(),
            "1000000000000000000000"
        );
    }

    #[test]
    fn from_str_rejects_invalid_text() {
        let text = UserId::new([7; 15]).to_string();
        let digits = &text[1..];

        for text in [
            // Another kind's.
            AccountId::new([7; 15]).to_string(),
            // Wrong length.
            text[1..].to_owned(),
            format!("{text}0"),
            // Not base62.
            format!("0{}-", &digits[1..]),
            // More than 15 bytes after the kind.
            format!("0{}", "z".repeat(NUM_DIGITS_AFTER_KIND)),
        ] {
            assert_eq!(
                text.parse::<UserId>(),
                Err(ResourceIdFromStrError),
                "{text}"
            );
        }
    }

    #[test]
    fn serde_roundtrip() {
        let id = AccountId::new(*b"0123456789abcde");
        let json = serde_json::to_string(&id).unwrap();
        assert_eq!(json, format!("\"{id}\""));
        assert_eq!(serde_json::from_str::<AccountId>(&json).unwrap(), id);
    }

    #[test]
    fn any_resource_id_roundtrip() {
        let id = AccountId::new(*b"0123456789abcde");
        let any = AnyResourceId::from(id);
        assert_eq!(any.to_string(), id.to_string());
        assert_eq!(id.to_string().parse::<AnyResourceId>(), Ok(any));
        assert_eq!(AccountId::from_bytes(any.to_bytes()), Ok(id));
        assert_eq!(
            UserId::from_bytes(any.to_bytes()),
            Err(ResourceIdFromBytesError)
        );
    }
}
