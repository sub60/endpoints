use alloc::borrow::Cow;
use core::fmt;
use core::str::FromStr;

const BASE62_ALPHABET: &[u8; 62] =
    b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

const NUM_DIGITS_AFTER_KIND: usize = 21;

pub type AccountId = ResourceId<{ Resource::Account as u8 }>;
pub type AnyoneId = ResourceId<{ Resource::Anyone as u8 }>;
pub type CacheId = ResourceId<{ Resource::Cache as u8 }>;
pub type CiBindingId = ResourceId<{ Resource::CiBinding as u8 }>;
pub type CiJobId = ResourceId<{ Resource::CiJob as u8 }>;
pub type IdentityId = ResourceId<{ Resource::Identity as u8 }>;
pub type InvoiceId = ResourceId<{ Resource::Invoice as u8 }>;
pub type PaymentMethodId = ResourceId<{ Resource::PaymentMethod as u8 }>;
pub type RobotId = ResourceId<{ Resource::Robot as u8 }>;
pub type SessionId = ResourceId<{ Resource::Session as u8 }>;
pub type TokenId = ResourceId<{ Resource::Token as u8 }>;
pub type UserId = ResourceId<{ Resource::User as u8 }>;

#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    Hash,
    schemars::JsonSchema,
    serde_with::SerializeDisplay,
    serde_with::DeserializeFromStr,
)]
#[schemars(rename_all = "snake_case")]
// Each kind's u8 repr is the first base62 digit of its IDs' text form, so it
// must never change, be reused after the kind is removed, or be >= 62.
#[repr(u8)]
pub enum Resource {
    Access = 5,
    Account = 1,
    Anyone = 3,
    Billing = 13,
    Cache = 2,
    CiBinding = 7,
    CiJob = 12,
    Identity = 10,
    Invoice = 8,
    PaymentMethod = 11,
    Robot = 6,
    Session = 9,
    StorePath = 14,
    Token = 4,
    User = 0,
}

// TODO: make `KIND_REPR` a `Resource` once `adt_const_params` is stable
// (https://github.com/rust-lang/rust/issues/95174).
#[derive(
    Copy,
    Clone,
    PartialEq,
    Eq,
    Hash,
    serde_with::SerializeDisplay,
    serde_with::DeserializeFromStr,
)]
pub struct ResourceId<const KIND_REPR: u8>([u8; 15]);

#[derive(
    Copy,
    Clone,
    PartialEq,
    Eq,
    Hash,
    schemars::JsonSchema,
    serde_with::SerializeDisplay,
    serde_with::DeserializeFromStr,
)]
#[schemars(with = "String", extend("pattern" = "^[0-9A-Za-z]{22}$"))]
pub struct AnyResourceId {
    kind: Resource,
    random: [u8; 15],
}

/// The error returned when parsing text that isn't a [`Resource`]'s name.
#[derive(Debug, Copy, Clone, PartialEq, Eq, derive_more::Display)]
#[display("unknown resource")]
pub struct ResourceFromStrError;

/// The error returned when converting bytes that aren't an ID of the expected
/// kind.
#[derive(Debug, Copy, Clone, PartialEq, Eq, derive_more::Display)]
#[display("the bytes are an ID of another kind")]
pub struct ResourceIdFromBytesError;

/// The error returned when parsing text that isn't an ID of the expected kind.
#[derive(Debug, Copy, Clone, PartialEq, Eq, derive_more::Display)]
#[display("invalid ID")]
pub struct ResourceIdFromStrError;

/// The error returned when converting an [`AnyResourceId`] whose kind isn't the
/// expected one.
#[derive(Debug, Copy, Clone, PartialEq, Eq, derive_more::Display)]
#[display("the ID is of another kind")]
pub struct ResourceIdKindMismatchError;

impl Resource {
    const ALL: [Self; 15] = [
        Self::Access,
        Self::Account,
        Self::Anyone,
        Self::Billing,
        Self::Cache,
        Self::CiBinding,
        Self::CiJob,
        Self::Identity,
        Self::Invoice,
        Self::PaymentMethod,
        Self::Robot,
        Self::Session,
        Self::StorePath,
        Self::Token,
        Self::User,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Access => "access",
            Self::Account => "account",
            Self::Anyone => "anyone",
            Self::Billing => "billing",
            Self::Cache => "cache",
            Self::CiBinding => "ci_binding",
            Self::CiJob => "ci_job",
            Self::Identity => "identity",
            Self::Invoice => "invoice",
            Self::PaymentMethod => "payment_method",
            Self::Robot => "robot",
            Self::Session => "session",
            Self::StorePath => "store_path",
            Self::Token => "token",
            Self::User => "user",
        }
    }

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

impl<const KIND_REPR: u8> ResourceId<KIND_REPR> {
    const KIND: Resource = match Resource::from_repr(KIND_REPR) {
        Some(kind) => kind,
        None => panic!("invalid repr"),
    };

    #[inline]
    pub const fn from_bytes(
        bytes: [u8; 16],
    ) -> Result<Self, ResourceIdFromBytesError> {
        match bytes {
            [kind, random @ ..] if kind == Self::KIND as u8 => Ok(Self(random)),
            _ => Err(ResourceIdFromBytesError),
        }
    }

    #[inline]
    pub const fn new(random: [u8; 15]) -> Self {
        Self(random)
    }

    #[inline]
    pub const fn to_bytes(self) -> [u8; 16] {
        let mut bytes = [Self::KIND as u8; 16];
        bytes.split_at_mut(1).1.copy_from_slice(&self.0);
        bytes
    }
}

impl AnyResourceId {
    #[inline]
    pub const fn from_bytes(
        bytes: [u8; 16],
    ) -> Result<Self, ResourceIdFromBytesError> {
        let [kind_repr, random @ ..] = bytes;
        match Resource::from_repr(kind_repr) {
            Some(kind) => Ok(Self { kind, random }),
            None => Err(ResourceIdFromBytesError),
        }
    }

    #[inline]
    pub const fn kind(self) -> Resource {
        self.kind
    }

    #[inline]
    pub const fn to_bytes(self) -> [u8; 16] {
        let mut bytes = [self.kind as u8; 16];
        bytes.split_at_mut(1).1.copy_from_slice(&self.random);
        bytes
    }
}

impl<const KIND: u8> fmt::Debug for ResourceId<KIND> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}Id({self})", Self::KIND)
    }
}

impl fmt::Debug for AnyResourceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}Id({self})", self.kind)
    }
}

impl fmt::Display for Resource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl<const KIND: u8> fmt::Display for ResourceId<KIND> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_id(Self::KIND, &self.0, f)
    }
}

impl fmt::Display for AnyResourceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_id(self.kind, &self.random, f)
    }
}

impl FromStr for Resource {
    type Err = ResourceFromStrError;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|resource| resource.as_str() == name)
            .ok_or(ResourceFromStrError)
    }
}

impl<const KIND: u8> FromStr for ResourceId<KIND> {
    type Err = ResourceIdFromStrError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match parse_id(s)? {
            (kind, random) if kind == Self::KIND => Ok(Self(random)),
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
        Self { kind: ResourceId::<KIND>::KIND, random: id.0 }
    }
}

impl<const KIND: u8> TryFrom<AnyResourceId> for ResourceId<KIND> {
    type Error = ResourceIdKindMismatchError;

    #[inline]
    fn try_from(id: AnyResourceId) -> Result<Self, Self::Error> {
        if id.kind == Self::KIND {
            Ok(Self(id.random))
        } else {
            Err(ResourceIdKindMismatchError)
        }
    }
}

impl<const KIND: u8> schemars::JsonSchema for ResourceId<KIND> {
    fn schema_name() -> Cow<'static, str> {
        format!("{:?}Id", Self::KIND).into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let kind = char::from(BASE62_ALPHABET[Self::KIND as usize]);
        schemars::json_schema!({
            "type": "string",
            "pattern": format!("^{kind}[0-9A-Za-z]{{21}}$"),
        })
    }
}

impl core::error::Error for ResourceFromStrError {}

impl core::error::Error for ResourceIdFromBytesError {}

impl core::error::Error for ResourceIdFromStrError {}

impl core::error::Error for ResourceIdKindMismatchError {}

fn write_id(
    kind: Resource,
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

fn parse_id(s: &str) -> Result<(Resource, [u8; 15]), ResourceIdFromStrError> {
    let mut bytes = s.bytes();

    let kind = bytes
        .next()
        .and_then(|digit| BASE62_ALPHABET.iter().position(|&c| c == digit))
        .and_then(|repr| Resource::from_repr(repr as u8))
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
    fn resource_names_round_trip() {
        for resource in Resource::ALL {
            let name = resource.as_str();
            assert_eq!(name.parse(), Ok(resource));
            assert_eq!(serde_json::to_value(resource).unwrap(), name);
            assert_eq!(
                serde_json::from_value::<Resource>(name.into()).unwrap(),
                resource
            );
        }
    }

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
