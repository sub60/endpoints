use alloc::borrow::Cow;
use core::fmt;
use core::str::FromStr;

const BASE62_ALPHABET: &[u8; 62] =
    b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

const NUM_DIGITS_AFTER_KIND: usize = 21;

pub type AccountId = ResourceId<{ IdKind::Account as u8 }>;
pub type AnyoneId = ResourceId<{ IdKind::Anyone as u8 }>;
pub type CacheId = ResourceId<{ IdKind::Cache as u8 }>;
pub type CiBindingId = ResourceId<{ IdKind::CiBinding as u8 }>;
pub type GrantId = ResourceId<{ IdKind::Grant as u8 }>;
pub type IdentityId = ResourceId<{ IdKind::Identity as u8 }>;
pub type InvoiceId = ResourceId<{ IdKind::Invoice as u8 }>;
pub type PaymentMethodId = ResourceId<{ IdKind::PaymentMethod as u8 }>;
pub type RobotId = ResourceId<{ IdKind::Robot as u8 }>;
pub type RobotTokenId = ResourceId<{ IdKind::RobotToken as u8 }>;
pub type SessionId = ResourceId<{ IdKind::Session as u8 }>;
pub type UserId = ResourceId<{ IdKind::User as u8 }>;
pub type UserTokenId = ResourceId<{ IdKind::UserToken as u8 }>;

// TODO: make `KIND` an `IdKind` once `adt_const_params` is stable
// (https://github.com/rust-lang/rust/issues/95174).
#[derive(Copy, Clone, PartialEq, Eq, Hash)]
pub struct ResourceId<const KIND: u8>(pub [u8; 15]);

/// The error returned when converting bytes that aren't an ID of the expected
/// kind.
#[derive(Debug, Copy, Clone, PartialEq, Eq, derive_more::Display)]
#[display("the bytes are an ID of another kind")]
pub struct IdFromBytesError;

/// The error returned when parsing text that isn't an ID of the expected kind.
#[derive(Debug, Copy, Clone, PartialEq, Eq, derive_more::Display)]
#[display("invalid ID")]
pub struct IdFromStrError;

// Each kind's u8 repr is the first base62 digit of its IDs' text form, so it
// must never change, be reused after the kind is removed, or be >= 62.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[repr(u8)]
enum IdKind {
    User = 0,
    Account = 1,
    Cache = 2,
    RobotToken = 3,
    UserToken = 4,
    Grant = 5,
    Robot = 6,
    CiBinding = 7,
    Invoice = 8,
    Session = 9,
    Identity = 10,
    PaymentMethod = 11,
    Anyone = 12,
}

impl<const KIND: u8> ResourceId<KIND> {
    const ID_KIND: IdKind = IdKind::from_repr(KIND);

    #[inline]
    pub const fn from_bytes(bytes: [u8; 16]) -> Result<Self, IdFromBytesError> {
        match bytes {
            [kind, random @ ..] if kind == Self::ID_KIND as u8 => {
                Ok(Self(random))
            },
            _ => Err(IdFromBytesError),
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

impl IdKind {
    const fn from_repr(repr: u8) -> Self {
        match repr {
            0 => Self::User,
            1 => Self::Account,
            2 => Self::Cache,
            3 => Self::RobotToken,
            4 => Self::UserToken,
            5 => Self::Grant,
            6 => Self::Robot,
            7 => Self::CiBinding,
            8 => Self::Invoice,
            9 => Self::Session,
            10 => Self::Identity,
            11 => Self::PaymentMethod,
            12 => Self::Anyone,
            _ => panic!("invalid repr"),
        }
    }

    /// The name of the type of the kind's IDs.
    const fn type_name(self) -> &'static str {
        match self {
            Self::User => "UserId",
            Self::Account => "AccountId",
            Self::Cache => "CacheId",
            Self::RobotToken => "RobotTokenId",
            Self::UserToken => "UserTokenId",
            Self::Grant => "GrantId",
            Self::Robot => "RobotId",
            Self::CiBinding => "CiBindingId",
            Self::Invoice => "InvoiceId",
            Self::Session => "SessionId",
            Self::Identity => "IdentityId",
            Self::PaymentMethod => "PaymentMethodId",
            Self::Anyone => "AnyoneId",
        }
    }
}

impl<const KIND: u8> fmt::Debug for ResourceId<KIND> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple(Self::ID_KIND.type_name())
            .field(&format_args!("{self}"))
            .finish()
    }
}

impl<const KIND: u8> fmt::Display for ResourceId<KIND> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut padded = [0; 16];
        padded[1..].copy_from_slice(&self.0);
        let mut number = u128::from_be_bytes(padded);

        let mut digits = [0; 1 + NUM_DIGITS_AFTER_KIND];
        digits[0] = BASE62_ALPHABET[Self::ID_KIND as usize];

        for digit in digits[1..].iter_mut().rev() {
            *digit = BASE62_ALPHABET[(number % 62) as usize];
            number /= 62;
        }

        f.write_str(str::from_utf8(&digits).expect("digits are ASCII"))
    }
}

impl<const KIND: u8> FromStr for ResourceId<KIND> {
    type Err = IdFromStrError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let digits = s
            .strip_prefix(char::from(BASE62_ALPHABET[Self::ID_KIND as usize]))
            .ok_or(IdFromStrError)?;

        if digits.len() != NUM_DIGITS_AFTER_KIND {
            return Err(IdFromStrError);
        }

        let mut number = 0u128;

        for digit in digits.bytes() {
            let value = BASE62_ALPHABET
                .iter()
                .position(|&c| c == digit)
                .ok_or(IdFromStrError)?;

            number = number * 62 + value as u128;
        }

        // The digits can encode numbers that don't fit in 15 bytes.
        if number >> 120 != 0 {
            return Err(IdFromStrError);
        }

        let [_, random @ ..] = number.to_be_bytes();
        Ok(Self(random))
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

impl<'de, const KIND: u8> serde::Deserialize<'de> for ResourceId<KIND> {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Self, D::Error> {
        struct Visitor<const KIND: u8>;

        impl<const KIND: u8> serde::de::Visitor<'_> for Visitor<KIND> {
            type Value = ResourceId<KIND>;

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

        deserializer.deserialize_str(Visitor::<KIND>)
    }
}

impl<const KIND: u8> schemars::JsonSchema for ResourceId<KIND> {
    fn schema_name() -> Cow<'static, str> {
        Self::ID_KIND.type_name().into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let kind = char::from(BASE62_ALPHABET[Self::ID_KIND as usize]);
        schemars::json_schema!({
            "type": "string",
            "pattern": format!("^{kind}[0-9A-Za-z]{{21}}$"),
        })
    }
}

impl core::error::Error for IdFromBytesError {}

impl core::error::Error for IdFromStrError {}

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
        assert_eq!(UserId::from_bytes(bytes), Err(IdFromBytesError));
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
            assert_eq!(text.parse::<UserId>(), Err(IdFromStrError), "{text}");
        }
    }

    #[test]
    fn serde_roundtrip() {
        let id = AccountId::new(*b"0123456789abcde");
        let json = serde_json::to_string(&id).unwrap();
        assert_eq!(json, format!("\"{id}\""));
        assert_eq!(serde_json::from_str::<AccountId>(&json).unwrap(), id);
    }
}
