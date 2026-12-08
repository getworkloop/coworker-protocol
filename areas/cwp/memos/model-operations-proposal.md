# Model operations: proposed CWP boundary

The Coworker Protocol ([[CWP]]) defines the contracts that cooperating systems can rely on; the Coworker Runtime ([[CWR]]) implements those contracts and may embed RBel to execute adapters. A Python application embeds CWR to use model operations. RBel host capabilities provide general I/O, including HTTP, rather than model-provider operations.

CWR provides a thin OpenResponses request wrapper and an OpenRouter Decisions adapter. The latter is provider-specific and is not an OpenResponses operation. Both adapters use host-provided HTTP; a host configures endpoints and credentials. Requests can disclose their inputs to the selected provider.

A future CWP model-operation contract must specify operation identity, request and result shapes, applicable grants and authorization, provider selection, errors, and the relationship to invocation records. Streaming, cancellation, and partial results also require semantics. These are proposals and open design work, not guarantees made by the current Python embedding. The experimental interface does not yet enforce CWP grants or establish CWP invocation records.

## Candidate complete-response operations

- **Responses:** input is an endpoint selection, model identifier, and OpenResponses input. The result is the complete OpenResponses response or an error.
- **Decisions:** input is an endpoint selection and an OpenRouter Decisions request containing its model, state, and questions. The result is the complete provider response or an error. This provider-specific operation is distinct from Responses.

The current Python CWR methods expose these shapes for experimentation. They do not yet constitute a normative protocol schema, apply CWP grants, or create invocation records. In particular, endpoint selection and permission enforcement require protocol design before these can be treated as portable CWP guarantees.
