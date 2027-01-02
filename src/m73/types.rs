use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::Phase;

/// Identity assigned in one named issuer's namespace.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Id {
    pub issuer: String,
    pub id: String,
}

impl Id {
    pub(crate) fn valid(&self) -> bool {
        !self.issuer.trim().is_empty() && !self.id.trim().is_empty()
    }
}

/// Catalogue state revisions against which the caller proposes to act.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Revisions {
    pub claim: Option<u64>,
    pub entry: Option<u64>,
    pub status: Option<u64>,
}

/// Original source and account binding. Display names and URLs confer no authority.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Owner {
    pub account: Id,
    pub source: Id,
}

/// Immutable release identity, including the complete platform manifest.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Release {
    pub module: String,
    pub version: String,
    pub artifacts: BTreeSet<Artifact>,
}

/// One published platform and artifact digest.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Artifact {
    pub platform: String,
    pub digest: String,
}

/// Governed scope reviewed together for one candidate.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Pin {
    pub proposal: Id,
    pub author: Id,
    pub catalogue: Id,
    pub base: String,
    pub head: String,
    pub source: Id,
    pub source_commit: String,
    pub source_tree: String,
    pub manifest_tree: String,
    pub index_tree: String,
    pub release: Release,
}

/// Local coordinates shared by original events and protected effect requests.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Scope {
    pub claim: Id,
    pub entry: Option<Id>,
    pub expected: Revisions,
}

/// Original normalized input. Source event and wire version remain part of the ingress identity.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Ingress {
    pub occurrence: Id,
    pub request: Id,
    pub producer: Id,
    pub scope: Scope,
    pub occurred_at: String,
    pub event: Event,
}

/// Closed input shapes. E295 v1 and v2 are separate original wire variants.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "wire", rename_all = "snake_case", deny_unknown_fields)]
pub enum Event {
    E294 {
        name: String,
        owner: Owner,
    },
    E001Proof {
        proof: Id,
    },
    E001Disposition {
        decision: Id,
        disposition: PublisherAction,
    },
    E295V1 {
        previous_owner: Owner,
        current_owner: Owner,
    },
    E295V2 {
        payload: E295Payload,
    },
    E296 {
        pin: Pin,
    },
    E297 {
        review: Id,
        assessment: Id,
    },
    E298 {
        acceptance: Id,
        publication: Id,
    },
    E299 {
        receipt: Id,
        action: StatusAction,
    },
}

/// E295 v2 has three closed arms with distinct owner requirements.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "disposition", rename_all = "snake_case", deny_unknown_fields)]
pub enum E295Disposition {
    Activated {
        current_owner: Owner,
    },
    Changed {
        previous_owner: Owner,
        current_owner: Owner,
    },
    Removed {
        previous_owner: Owner,
    },
}

/// E295 v2 payload with canonical flat disposition and owner fields.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct E295Payload {
    pub occurred_at: String,
    pub claim: Id,
    pub claim_revision: u64,
    pub request: Id,
    pub evidence: Vec<Id>,
    #[serde(flatten)]
    pub disposition: E295Disposition,
}

impl<'de> Deserialize<'de> for E295Payload {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "snake_case")]
        enum Arm {
            Activated,
            Changed,
            Removed,
        }

        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            occurred_at: String,
            claim: Id,
            claim_revision: u64,
            request: Id,
            evidence: Vec<Id>,
            disposition: Arm,
            #[serde(default, deserialize_with = "present_owner")]
            previous_owner: Option<Owner>,
            #[serde(default, deserialize_with = "present_owner")]
            current_owner: Option<Owner>,
        }

        fn present_owner<'de, D: serde::Deserializer<'de>>(
            deserializer: D,
        ) -> Result<Option<Owner>, D::Error> {
            Owner::deserialize(deserializer).map(Some)
        }

        let wire = Wire::deserialize(deserializer)?;
        let disposition = match (wire.disposition, wire.previous_owner, wire.current_owner) {
            (Arm::Activated, None, Some(current_owner)) => {
                E295Disposition::Activated { current_owner }
            }
            (Arm::Changed, Some(previous_owner), Some(current_owner)) => E295Disposition::Changed {
                previous_owner,
                current_owner,
            },
            (Arm::Removed, Some(previous_owner), None) => {
                E295Disposition::Removed { previous_owner }
            }
            _ => {
                return Err(serde::de::Error::custom(
                    "invalid owner fields for E295 v2 disposition",
                ));
            }
        };
        Ok(Self {
            occurred_at: wire.occurred_at,
            claim: wire.claim,
            claim_revision: wire.claim_revision,
            request: wire.request,
            evidence: wire.evidence,
            disposition,
        })
    }
}

/// Catalogue controller's immutable publisher decision arm.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PublisherAction {
    ClaimRecorded,
    ClaimRefused,
    SourceMoved,
    Removed,
}

/// Exact fact selector declared by the M73 publisher disposition value object.
pub const M73_PUBLISHER_DISPOSITION_FACT_KEY: &str = "m73.publisher_disposition";

/// Typed value of the M73-owned E001 publisher disposition fact.
///
/// The accepted value object declares these exact members. The six nested JSON objects stay
/// opaque here because the accepted M73 value object does not define their inner codecs.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct M73PublisherDispositionValue {
    pub disposition: PublisherAction,
    pub claim: Map<String, Value>,
    pub original_request: Map<String, Value>,
    pub previous_revision: Map<String, Value>,
    pub decision_revision: Map<String, Value>,
    pub actor_authority: Map<String, Value>,
    pub disposition_proof: Map<String, Value>,
}

/// The E001 v1 payload fields, parameterized by the owning source's logical codecs.
///
/// FR-1546 defines FactKey, Revision and Coverage as source-owned logical types. M73 binds only
/// its defined fact value and leaves those outer types for the source adapter to supply.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct E001V1Record<TFactKey, TValue, TRevision, TCoverage> {
    pub fact_key: TFactKey,
    pub value: TValue,
    pub revision: TRevision,
    pub coverage: TCoverage,
}

/// E001 v1 record shape for M73's publisher disposition fact.
pub type M73PublisherDispositionE001<TFactKey, TRevision, TCoverage> =
    E001V1Record<TFactKey, M73PublisherDispositionValue, TRevision, TCoverage>;

/// Qualified readback distinguishes owner absence and both forms of active departure.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum PublisherOutcome {
    ClaimRecorded {
        proof: Id,
        current: Owner,
        catalogue: CatalogueCommit,
    },
    ClaimRefused {
        proof: Id,
        original_attempt: Id,
        reason: String,
    },
    SourceMoved {
        proof: Id,
        previous: Owner,
        current: Owner,
        catalogue: CatalogueCommit,
    },
    CancelReservation {
        reservation: Id,
        no_prior_owner: Id,
    },
    VoluntaryDeparture {
        previous: Owner,
        catalogue: CatalogueCommit,
        offerings: Vec<DepartureOffering>,
    },
    InvoluntaryDeparture {
        previous: Owner,
        catalogue: CatalogueCommit,
        history: HistoryCut,
        dispositions: Vec<StatusReceipt>,
    },
}

impl PublisherOutcome {
    pub(crate) fn action(&self) -> PublisherAction {
        match self {
            Self::ClaimRecorded { .. } => PublisherAction::ClaimRecorded,
            Self::ClaimRefused { .. } => PublisherAction::ClaimRefused,
            Self::SourceMoved { .. } => PublisherAction::SourceMoved,
            Self::CancelReservation { .. }
            | Self::VoluntaryDeparture { .. }
            | Self::InvoluntaryDeparture { .. } => PublisherAction::Removed,
        }
    }
}

#[cfg(test)]
mod e001_fact_tests {
    use super::*;
    use ix_trace_rs::trace;

    fn object(entries: &[(&str, Value)]) -> Map<String, Value> {
        entries
            .iter()
            .map(|(key, value)| ((*key).to_owned(), value.clone()))
            .collect()
    }

    #[test]
    #[trace("FR-1627-AC-2")]
    fn publisher_disposition_fact_uses_the_declared_key_and_value_members() {
        let value = M73PublisherDispositionValue {
            disposition: PublisherAction::ClaimRecorded,
            claim: object(&[("id", Value::String("claim-1".into()))]),
            original_request: object(&[("id", Value::String("request-1".into()))]),
            previous_revision: object(&[("revision", Value::from(3))]),
            decision_revision: object(&[("revision", Value::from(4))]),
            actor_authority: object(&[("actor", Value::String("maintainer-1".into()))]),
            disposition_proof: object(&[("commit", Value::String("commit-1".into()))]),
        };
        let value_json = serde_json::to_value(&value).unwrap();
        let fields = value_json.as_object().unwrap();
        assert_eq!(
            fields.keys().map(String::as_str).collect::<BTreeSet<_>>(),
            BTreeSet::from([
                "actor_authority",
                "claim",
                "decision_revision",
                "disposition",
                "disposition_proof",
                "original_request",
                "previous_revision",
            ])
        );
        assert_eq!(fields["disposition"], "claim_recorded");
        assert_eq!(
            M73_PUBLISHER_DISPOSITION_FACT_KEY,
            "m73.publisher_disposition"
        );
        assert_eq!(
            serde_json::from_value::<M73PublisherDispositionValue>(value_json).unwrap(),
            value.clone()
        );

        // These object values exercise the generic outer slots without defining their codecs.
        type Record =
            M73PublisherDispositionE001<Map<String, Value>, Map<String, Value>, Map<String, Value>>;
        let record = Record {
            fact_key: object(&[("opaque_key", Value::String("provider-defined".into()))]),
            value,
            revision: object(&[("opaque_revision", Value::String("provider-defined".into()))]),
            coverage: object(&[("opaque_coverage", Value::String("provider-defined".into()))]),
        };
        let record_json = serde_json::to_value(&record).unwrap();
        assert_eq!(
            record_json
                .as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .collect::<BTreeSet<_>>(),
            BTreeSet::from(["coverage", "fact_key", "revision", "value"])
        );
        assert_eq!(
            serde_json::from_value::<Record>(record_json).unwrap(),
            record
        );
    }
}

/// Independently witnessed Git catalogue/index publication.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogueCommit {
    pub repository: Id,
    pub base: String,
    pub head: String,
    pub commit: String,
    pub manifest_tree: String,
    pub index_tree: String,
}

/// Complete, source-qualified listed history at one authoritative revision.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct HistoryCut {
    pub reference: Id,
    pub catalogue_revision: String,
    pub releases: BTreeSet<ListedRelease>,
}

/// One historical offering with its exact version and digest set.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ListedRelease {
    pub entry: Id,
    pub release: Release,
}

/// Readback of exact offering custody when a publisher leaves voluntarily.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DepartureOffering {
    pub entry: Id,
    pub offering: Offering,
    pub authority: Id,
}

/// Status effects use their original status revision and full targeted digest set.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StatusAction {
    Advisory,
    Blocked,
    Restored,
    Withdrawn,
}

/// Effective serving condition of one published revision.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Condition {
    Listed,
    Advisory,
    Blocked,
    Withdrawn,
}

impl Condition {
    pub(crate) fn phase(self) -> Phase {
        match self {
            Self::Listed => Phase::Listed,
            Self::Advisory => Phase::Advisory,
            Self::Blocked => Phase::Blocked,
            Self::Withdrawn => Phase::Withdrawn,
        }
    }
}

/// Published revision independent of a candidate being considered.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Offering {
    pub acceptance: Id,
    pub release: Release,
    pub catalogue: CatalogueCommit,
    pub condition: Condition,
    pub status_revision: u64,
    pub status_receipt: Option<Id>,
    pub continuation: Option<Id>,
}

/// Original authorized result of an exact maintainer status write.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StatusReceipt {
    pub identity: Id,
    pub request: Id,
    pub target: ListedRelease,
    pub expected: u64,
    pub resulting: u64,
    pub action: StatusAction,
    pub reason: String,
    pub lifted_cause: Option<Id>,
    pub current_custody: Id,
    pub catalogue: CatalogueCommit,
}

/// Exact owning effect state for the same M45 review identity and round.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ReviewCustody {
    NoReview {
        original: Id,
        candidate: Id,
        request: Id,
        head: String,
    },
    Settled {
        original: Id,
        review: Id,
        round: u64,
        candidate: Id,
        request: Id,
        head: String,
        findings: BTreeSet<Id>,
        posting: Id,
    },
    Transferred {
        original: Id,
        review: Id,
        round: u64,
        candidate: Id,
        request: Id,
        head: String,
        findings: BTreeSet<Id>,
        posting: Id,
    },
}

/// Original M45 review request readback.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewAdmission {
    pub review: Id,
    pub request: Id,
    pub candidate: Id,
    pub head: String,
    pub round: u64,
}

/// Coordinates for independent M45 review custody re-read.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReviewQuery {
    pub scope: Scope,
    pub candidate: Id,
    pub head: String,
    pub request: Id,
    pub admission: Option<ReviewAdmission>,
}

/// Exact independently attributable assessment for the original candidate.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Assessment {
    pub identity: Id,
    pub admission: ReviewAdmission,
    pub pin: Pin,
    pub reviewer: Id,
    pub required_method: Id,
    pub evidence: Id,
    pub covered: BTreeSet<Artifact>,
    pub outcome: ReviewResult,
}

/// Review outcome does not authorize publication.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ReviewResult {
    Accepted,
    Refused { findings: BTreeSet<Id> },
}

/// Complete status of earlier offerings supplied by their owner at this cut.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum EarlierOffering {
    Absent {
        history: HistoryCut,
    },
    Present {
        offering: Box<Offering>,
        evidence: Id,
    },
}

/// Declared scope of a cancellation from the original protected operation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum CancellationScope {
    WholeEntry {
        history: HistoryCut,
        withdrawn: Vec<StatusReceipt>,
    },
    CandidateOnly {
        retained: Box<Offering>,
        custody: Id,
    },
}

/// Exact candidate cancellation with separately owned review settlement.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Cancellation {
    pub receipt: Id,
    pub request: Id,
    pub candidate_request: Id,
    pub candidate: Id,
    pub candidate_head: String,
    pub review: ReviewCustody,
    pub scope: CancellationScope,
}

/// Candidate and review custody expected at the protected cancellation boundary.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CancellationPlan {
    pub candidate_request: Id,
    pub candidate: Id,
    pub candidate_head: String,
    pub review: ReviewCustody,
    pub scope: CancellationScope,
}

impl Cancellation {
    pub(crate) fn plan(&self) -> CancellationPlan {
        CancellationPlan {
            candidate_request: self.candidate_request.clone(),
            candidate: self.candidate.clone(),
            candidate_head: self.candidate_head.clone(),
            review: self.review.clone(),
            scope: self.scope.clone(),
        }
    }
}

/// Authenticated, attributed guard facts read by the catalogue owner adapter.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Facts {
    Reservation {
        catalogue_proof: Id,
        history: Id,
        name: String,
        owner: Owner,
    },
    Ownership {
        proof: Id,
        original_claim: Id,
        owner: Owner,
        name: String,
        proof_commit: String,
        default_head: String,
    },
    Publisher {
        decision: Id,
        revision: u64,
        outcome: PublisherOutcome,
    },
    Submission {
        pin: Pin,
        owner: Owner,
        checked_scope: Id,
        history: HistoryCut,
        review: Option<ReviewCustody>,
        permission: Box<Permission>,
        supersession: Option<Box<Permission>>,
    },
    Reviewed {
        assessment: Assessment,
        owner: Owner,
        prior: EarlierOffering,
    },
    Published {
        effect: Box<EffectWitness>,
        receipt: Id,
        acceptance: Id,
        owner: Owner,
        commit: CatalogueCommit,
        history: HistoryCut,
        version_clear: Id,
    },
    Status {
        receipt: StatusReceipt,
        history: HistoryCut,
    },
    Cancelled {
        cancellation: Cancellation,
        effect: Box<EffectWitness>,
    },
}

/// Role and capability are exact declared references, not display labels.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    CatalogueController,
    Publisher,
    Maintainer,
    IndependentReviewer,
}

/// Verified scoped capability at the original evidence cut.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Authority {
    pub actor: Id,
    pub role: Role,
    pub grant: Id,
    pub grant_revision: u64,
    pub policy: Id,
    pub scope: Scope,
}

/// The authority adapter authenticates the occurrence and returns records from declared owners.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerifiedIngress {
    pub original: Ingress,
    pub authority: Authority,
    pub evidence: Vec<Id>,
    pub facts: Facts,
}

/// A provider mutation requires a distinct narrowly scoped permission.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Effect {
    Publisher {
        action: PublisherAction,
        owner: Owner,
        successor: Option<Owner>,
        proof: Id,
        commit: CatalogueCommit,
        departure: Option<Box<DeparturePlan>>,
    },
    RequestReview {
        pin: Pin,
    },
    SupersedeReview {
        replacement: Pin,
        prior: ReviewCustody,
    },
    CancelCandidate {
        plan: Box<CancellationPlan>,
    },
    Publish {
        acceptance: Id,
        pin: Pin,
        history: HistoryCut,
        version_clear: Id,
    },
    Status {
        target: ListedRelease,
        action: StatusAction,
        status_revision: u64,
        lifted_cause: Option<Id>,
        commit: CatalogueCommit,
    },
}

/// All releases and expected custody dispositions fenced by an active removal.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum DeparturePlan {
    Voluntary {
        history: HistoryCut,
        offerings: Vec<DepartureOffering>,
    },
    Involuntary {
        history: HistoryCut,
        dispositions: Vec<StatusReceipt>,
    },
}

/// Immutable request for one effect. The provider key is bound by the permission owner.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EffectRequest {
    pub original: Id,
    pub scope: Scope,
    pub effect: Effect,
}

/// Current grant and exact provider base/head evidence bound to the original effect.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Permission {
    pub reference: Id,
    pub authority: Authority,
    pub request: EffectRequest,
    pub provider: Id,
    pub provider_key: Id,
    pub provider_revision: Id,
}

/// Provider effects are addressed by the original occurrence and exact kind.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct IntentKey {
    pub original: Id,
    pub permission: Id,
}

/// One durable dispatch claim. Provider admission must compare every part of the fence.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DispatchClaim {
    pub key: IntentKey,
    pub permission: Permission,
    pub attempt: u64,
    pub catalogue_revision: Revisions,
}

/// Exact protected mutation independently observed after admission.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EffectWitness {
    pub claim: DispatchClaim,
    pub receipt: Id,
    pub admission: Option<ReviewAdmission>,
}

/// Independently read evidence can be unavailable or conflict with the selected original.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Read<T> {
    Verified(T),
    Unavailable,
    Conflicting,
}

/// Scoped provider readback after claim, including verified absence of an effect.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ProviderOutcome {
    Committed {
        effect: Box<EffectWitness>,
    },
    NoEffect {
        claim: Box<DispatchClaim>,
        receipt: Id,
        admission_fence: Id,
    },
}

/// Available owner inputs come through this trusted adapter, never through request JSON.
pub trait Owners {
    /// Authenticate and attribute the immutable envelope before custody of an occurrence.
    fn authenticate_ingress(&mut self, input: &Ingress) -> Read<Authority>;
    /// Check current scope only after the store excludes conflicts and settled replay.
    fn current_ingress(&mut self, _input: &Ingress) -> Read<()> {
        Read::Verified(())
    }
    fn ingress(&mut self, input: &Ingress) -> Read<VerifiedIngress>;
    fn permission(&mut self, request: &EffectRequest) -> Read<Permission>;
    /// Reads the original result or terminally fences this exact attempt at the provider.
    /// A no-effect receipt must exclude every later admission of the same attempt.
    fn reconcile_or_fence(&mut self, claim: &DispatchClaim) -> Read<ProviderOutcome>;
    /// Reads the independent complete posting/finding settlement or custody transfer.
    fn review_custody(&mut self, query: &ReviewQuery) -> Read<ReviewCustody>;
    /// Atomically compare the permission, grant and provider coordinates at admission.
    fn dispatch_if_current(&mut self, claim: &DispatchClaim) -> Read<ProviderOutcome>;
}

/// Stable result reasons used by callers and stored as audit evidence.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    AuthorityUnavailable,
    EvidenceUnavailable,
    ConflictingEvidence,
    IdentityConflict,
    WrongScope,
    WrongPhase,
    StaleRevision,
    Reserved,
    InvalidPublisher,
    InvalidPin,
    InvalidReview,
    InvalidPublication,
    InvalidStatus,
    IncompleteHistory,
    PublisherDispositionUnbound,
    UnsupportedWire,
    Terminal,
    ProviderFenceUnavailable,
    ProviderFenceMoved,
    OriginalUncertain,
    VerifiedNoEffect,
    PermissionUnavailable,
    InvalidInput,
}

/// Which pinned table edge a decision took and which subject advanced.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Transition {
    pub row: String,
    pub subject: Id,
    pub from: Phase,
    pub to: Phase,
}

/// Original M73-owned fact projected by the move.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectedEvent {
    pub occurrence: Id,
    pub request: Id,
    pub scope: Scope,
    pub event: Event,
}

/// Board-owned channel receipt contract, pinned to the receiver revision.
pub use ix_factory_contracts::{
    identity::{QualifiedRef, SubjectRevision},
    scope::OriginalEvidence,
};

/// A settled result is immutable. Holds are retained as unsettled attempts.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum Decision {
    Applied {
        transitions: Vec<Transition>,
        intents: Vec<IntentKey>,
        evidence: Vec<Id>,
        events: Vec<ProjectedEvent>,
        #[serde(default)]
        channel_evidence: Vec<OriginalEvidence>,
    },
    Refused {
        reason: Reason,
    },
    Held {
        reason: Reason,
    },
    Prepared {
        intent: IntentKey,
    },
    Committed {
        receipt: Id,
    },
}

/// Original result plus indication of whether the delivery was a replay.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Delivery {
    pub replay: bool,
    pub result: Decision,
}

/// Inspectable entry projection under the current catalogue record.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EntryView {
    pub entry: Id,
    pub revision: u64,
    pub phase: Phase,
    pub candidate: Option<Pin>,
    pub offering: Option<Offering>,
    pub historical_offerings: Vec<Offering>,
    pub is_served: bool,
}

/// Inspectable publisher projection and its independent entries.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PublisherView {
    pub claim: Id,
    pub name: String,
    pub original_owner: Owner,
    pub owner: Owner,
    pub revision: u64,
    pub phase: Phase,
    pub entries: Vec<EntryView>,
}

/// Stable error categories for broken infrastructure or invalid persisted data.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ErrorCode {
    Store,
    StoredData,
    Input,
    Git,
    /// Readable native records prove an invalid or stale candidate.
    NativeConflict,
}

impl ErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Store => "store",
            Self::StoredData => "stored_data",
            Self::Input => "input",
            Self::Git => "git",
            Self::NativeConflict => "native_conflict",
        }
    }
    pub fn all() -> &'static [Self] {
        &[
            Self::Store,
            Self::StoredData,
            Self::Input,
            Self::Git,
            Self::NativeConflict,
        ]
    }
    pub fn from_code(code: &str) -> Option<Self> {
        Self::all()
            .iter()
            .copied()
            .find(|item| item.as_str() == code)
    }
}

/// Infrastructure failures have a stable code and retain a readable diagnostic.
#[derive(Debug, thiserror::Error)]
#[error("{code:?}: {message}")]
pub struct Error {
    pub code: ErrorCode,
    pub message: Box<str>,
}

impl Error {
    pub(crate) fn new(code: ErrorCode, message: impl Into<Box<str>>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}
