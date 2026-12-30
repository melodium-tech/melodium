//! Upload sessions to run storage, and the presigned requests they hand out.

use crate::Uuid;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// An HTTP method.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "UPPERCASE")]
#[non_exhaustive]
pub enum HttpMethod {
    /// `GET`.
    Get,
    /// `HEAD`.
    Head,
    /// `POST`.
    Post,
    /// `PUT`.
    Put,
    /// `DELETE`.
    Delete,
    /// `CONNECT`.
    Connect,
    /// `OPTIONS`.
    Options,
    /// `TRACE`.
    Trace,
    /// `PATCH`.
    Patch,
}

impl HttpMethod {
    /// As HTTP writes it.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Head => "HEAD",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Delete => "DELETE",
            Self::Connect => "CONNECT",
            Self::Options => "OPTIONS",
            Self::Trace => "TRACE",
            Self::Patch => "PATCH",
        }
    }

    /// The method named `name`, in capitals.
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "GET" => Self::Get,
            "HEAD" => Self::Head,
            "POST" => Self::Post,
            "PUT" => Self::Put,
            "DELETE" => Self::Delete,
            "CONNECT" => Self::Connect,
            "OPTIONS" => Self::Options,
            "TRACE" => Self::Trace,
            "PATCH" => Self::Patch,
            _ => return None,
        })
    }
}

impl std::fmt::Display for HttpMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// One HTTP request to send to storage: the method, the URL, and the headers to send with it.
///
/// The URL carries a signature granting access to one object until it expires: it is a credential.
/// `Debug` leaves it out, and it never belongs in logs.
#[derive(Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageRequest {
    /// `GET` or `PUT`.
    pub method: HttpMethod,
    /// The URL, signed.
    pub url: String,
    /// Headers the request must carry as they are, the signature covering them.
    pub headers: BTreeMap<String, String>,
}

impl std::fmt::Debug for StorageRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StorageRequest")
            .field("method", &self.method)
            .field("url", &"<presigned>")
            .field("headers", &self.headers)
            .finish()
    }
}

/// How to upload an object.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum StorageUpload {
    /// The whole object in one `PUT`.
    Single {
        /// The `PUT`.
        request: StorageRequest,
    },
    /// Parts of `part_size` bytes, the last one being shorter, each with its own `PUT`, in order:
    /// `parts[0]` uploads part 1. The `ETag` header storage answers to each part is sent back at
    /// completion, as a `StorageUploadedPart`.
    Multipart {
        /// The size of each part, in bytes, the last one being shorter.
        part_size: u64,
        /// The requests of the parts, in order.
        parts: Vec<StorageRequest>,
    },
}

/// A part of a multipart upload, as storage acknowledged it.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageUploadedPart {
    /// From 1.
    pub part_number: u32,
    /// The `ETag` header of storage's answer to the part's `PUT`, quotes included.
    pub etag: String,
}

/// Opens an upload session: `POST /execution/run/{id}/storage/uploads`. The size is given at
/// completion, as writers stream what they upload.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageUploadOpen {
    /// What the object is for.
    pub purpose: StorageUploadPurpose,
    /// `application/octet-stream` when absent.
    #[serde(default)]
    pub media_type: Option<String>,
    /// When known: an object up to 64 MiB is then uploaded with a single `PUT` of exactly that
    /// size.
    #[serde(default)]
    pub size: Option<u64>,
}

/// What an uploaded object is for. Each purpose checks its own rules when the session opens.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum StorageUploadPurpose {
    /// The archive of a cache of the run.
    Cache {
        /// The name of the cache.
        name: String,
    },
    /// A file of a pending artifact of the run, at `path`: relative, `/`-separated, without
    /// empty, `.` or `..` segments, opened once per artifact. Its media type is guessed from the
    /// extension when absent.
    ArtifactFile {
        /// The artifact.
        artifact_id: Uuid,
        /// The path of the file in it.
        path: String,
    },
}

/// An upload session just opened.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageUploadStart {
    /// The id of the session.
    pub upload_id: Uuid,
    /// How to upload.
    pub upload: StorageUploadMode,
}

/// How an upload session uploads.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum StorageUploadMode {
    /// Ask for parts in batches with `StoragePartsRequest`, then complete with the size.
    Parts,
    /// The whole object in one `PUT`, of the size given; then complete.
    Single {
        /// The `PUT`.
        request: StorageRequest,
    },
}

/// Presigns parts `first` to `first + count - 1` (1 to 64 parts, numbered up to 10,000):
/// `POST .../storage/uploads/{upload_id}/parts`. `part_size` is the largest part of the batch the
/// writer sends, 5 MiB to 5 GiB, the last part of the upload being shorter; parts beyond those
/// presigned so far reserve that much each in the quota. Presigning a part again is fine.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StoragePartsRequest {
    /// The number of the first part, from 1.
    pub first: u32,
    /// How many parts, 1 to 64.
    pub count: u32,
    /// The largest part of the batch, in bytes, 5 MiB to 5 GiB.
    pub part_size: u64,
}

/// Presigned parts of an upload session.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageParts {
    /// The response header of each part's `PUT` to send back at completion, as `etag` of a
    /// `StorageUploadedPart`.
    pub tag_header: String,
    /// The parts, in order.
    pub parts: Vec<StoragePresignedPart>,
}

/// One part to upload.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StoragePresignedPart {
    /// Its number, from 1.
    pub part_number: u32,
    /// The `PUT` that uploads it.
    pub request: StorageRequest,
}

/// Completes an upload session: `POST .../storage/uploads/{upload_id}/complete`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
pub struct StorageUploadCompletion {
    /// SHA-256 of what was uploaded, lowercase hexadecimal.
    pub sha256: String,
    /// Bytes uploaded: at most what the parts reserved, exactly the size given for a single `PUT`.
    pub size: u64,
    /// Every part uploaded, from 1 without gaps; none for a single `PUT`.
    #[serde(default)]
    pub parts: Vec<StorageUploadedPart>,
}

/// What a completed upload became, as its purpose tells.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[serde(rename_all = "snake_case")]
pub enum StorageUploadCompleted {
    /// The current version of a cache of the run, `version` being the upload.
    Cache {
        /// The name of the cache.
        name: String,
        /// Its new current version.
        version: Uuid,
    },
    /// A cache holding what its current version holds: nothing new was kept, the current version
    /// stays.
    Unchanged,
    /// A file of a pending artifact of the run, uploaded; complete the artifact once all are.
    ArtifactFile {
        /// The artifact.
        artifact_id: Uuid,
        /// The path of the file in it.
        path: String,
    },
}
