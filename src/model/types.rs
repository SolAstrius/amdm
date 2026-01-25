use nutype::nutype;

#[nutype(
    validate(greater = 0),
    derive(
        Debug, Clone, Copy, PartialEq, Eq, Hash,
        Serialize, Deserialize, Display,
    )
)]
pub struct SongId(u64);

#[nutype(
    sanitize(trim, lowercase),
    validate(not_empty),
    derive(
        Debug, Clone, PartialEq, Eq, Hash,
        Serialize, Deserialize, Display,
    )
)]
pub struct ArtistSlug(String);

#[nutype(
    sanitize(trim, lowercase),
    validate(not_empty),
    derive(
        Debug, Clone, PartialEq, Eq, Hash,
        Serialize, Deserialize, Display,
    )
)]
pub struct SongSlug(String);

#[nutype(
    derive(
        Debug, Clone, Copy, PartialEq, Eq, Hash,
        Serialize, Deserialize, Display,
    )
)]
pub struct ViewCount(u64);

#[nutype(
    validate(greater_or_equal = -11, less_or_equal = 11),
    derive(
        Debug, Clone, Copy, PartialEq, Eq, Hash,
        Serialize, Deserialize, Display,
    )
)]
pub struct Tonality(i8);
