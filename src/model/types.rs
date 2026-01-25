//! Validated newtypes for IDs and slugs.
//!
//! These types ensure that values meet validation requirements at construction time.
//! Use `try_new()` to create instances.

use nutype::nutype;

/// A unique song identifier.
///
/// Song IDs are positive integers assigned by amdm.ru.
///
/// # Example
///
/// ```
/// use amdm::SongId;
///
/// let id = SongId::try_new(12345)?;
/// println!("Song ID: {}", id);
/// # Ok::<(), amdm::SongIdError>(())
/// ```
#[nutype(
    validate(greater = 0),
    derive(
        Debug,
        Clone,
        Copy,
        PartialEq,
        Eq,
        Hash,
        Serialize,
        Deserialize,
        Display,
    )
)]
pub struct SongId(u64);

/// A URL slug for an artist.
///
/// Artist slugs are lowercase, non-empty strings used in URLs.
/// The value is automatically trimmed and lowercased on creation.
///
/// # Example
///
/// ```
/// use amdm::ArtistSlug;
///
/// let slug = ArtistSlug::try_new("Kino")?;
/// assert_eq!(slug.as_ref(), "kino"); // Lowercased automatically
/// # Ok::<(), amdm::ArtistSlugError>(())
/// ```
#[nutype(
    sanitize(trim, lowercase),
    validate(not_empty),
    derive(
        Debug,
        Clone,
        PartialEq,
        Eq,
        Hash,
        Serialize,
        Deserialize,
        Display,
        AsRef,
    )
)]
pub struct ArtistSlug(String);

/// A URL slug for a song.
///
/// Song slugs are lowercase, non-empty strings used in URLs.
/// The value is automatically trimmed and lowercased on creation.
///
/// # Example
///
/// ```
/// use amdm::SongSlug;
///
/// let slug = SongSlug::try_new("gruppa-krovi")?;
/// assert_eq!(slug.as_ref(), "gruppa-krovi");
/// # Ok::<(), amdm::SongSlugError>(())
/// ```
#[nutype(
    sanitize(trim, lowercase),
    validate(not_empty),
    derive(
        Debug,
        Clone,
        PartialEq,
        Eq,
        Hash,
        Serialize,
        Deserialize,
        Display,
        AsRef,
    )
)]
pub struct SongSlug(String);

/// A view count for a song.
///
/// Represents the number of times a song has been viewed on the site.
#[nutype(derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    Display,
))]
pub struct ViewCount(u64);

/// A tonality adjustment (transposition in semitones).
///
/// Values range from -11 to +11 semitones, representing the full range
/// of possible transpositions within an octave.
///
/// # Example
///
/// ```
/// use amdm::Tonality;
///
/// let up_two = Tonality::try_new(2)?;   // Transpose up 2 semitones
/// let down_three = Tonality::try_new(-3)?; // Transpose down 3 semitones
/// # Ok::<(), amdm::TonalityError>(())
/// ```
#[nutype(
    validate(greater_or_equal = -11, less_or_equal = 11),
    derive(
        Debug, Clone, Copy, PartialEq, Eq, Hash,
        Serialize, Deserialize, Display,
    )
)]
pub struct Tonality(i8);
