This document describes the implemented HTTP routes, their request and response models, validation rules and frontend integration requirements. IDs and lecture data in examples are illustrative: use identifiers returned by your own backend.

## Contents

- [Connection and conventions](#Connection%20and%20conventions)
- [Route overview](#Route%20overview)
- [JSON models](#JSON%20models)
- [Service information](#Service%20information)
- [Profiles](#Profiles)
- [Schedules](#Schedules)
- [Subjects](#Subjects)
- [Subject links](#Subject%20links)
- [Subject notes](#Subject%20notes)
- [Error handling](#Error%20handling)
- [Frontend integration](#Frontend%20integration)
- [Current limitations](#Current%20limitations)

## Connection and conventions

|Setting|Current behavior|
|---|---|
|Base URL|`http://127.0.0.1:8081`|
|API prefix|None: use `/profiles`, not `/api/profiles`|
|Binding|Loopback only; no built-in TLS|
|Authentication|None; no token, API key or session cookie required|
|JSON request header|`Content-Type: application/json`|
|Successful data responses|JSON object or array directly, without a `data` wrapper|
|Successful DELETE|`204 No Content`, empty body|
|Service information|Plain text|
|Pagination|None; collection routes return all results|
|CORS|No CORS middleware or preflight support configured|

Run `cargo run` from `backend/` to start the backend. It creates or opens `dashboard.db` relative to its working directory and applies migrations. The binding and database URL are defined in code; the backend does not load `.env` settings.

Use the exact documented paths without an extra trailing slash. Braced path segments are placeholders. GET and DELETE requests do not need a body. POST and PUT inputs are JSON objects. `Accept: application/json` is optional and does not make plain-text/empty error responses JSON.

IDs are database-generated JSON integers, parsed as signed 64-bit integers in URL paths. Non-integer or out-of-range path values produce `400`. Profile GET/PUT additionally reject zero and negative IDs with `400`; other routes do not enforce positivity explicitly and generally return `404` when no matching record exists. Do not assume IDs are sequential without gaps. JavaScript numbers cannot represent all 64-bit integers exactly; the current API does not offer string IDs as an alternative.

## Route overview

All implemented application operations are listed below. GET routes also receive Axum's automatic HEAD handling; use GET for response data.

|Method|Route|Input|Success|
|---|---|---|---|
|GET|`/`|None|`200` plain text|
|GET|`/profiles`|None|`200` `Profile[]`|
|POST|`/profiles`|`ProfileInput` JSON|`201` `Profile`|
|GET|`/profiles/{id}`|None|`200` `Profile`|
|PUT|`/profiles/{id}`|`ProfileInput` JSON|`200` `Profile`|
|GET|`/profiles/{id}/schedule/day`|Required query `date=YYYY-MM-DD`|`200` `Lecture[]`|
|GET|`/profiles/{id}/schedule/week`|Required query `date=YYYY-MM-DD`|`200` `Lecture[]`|
|GET|`/profiles/{id}/subjects`|None|`200` `Subject[]`|
|GET|`/profiles/{id}/subjects/{subject_id}/links`|None|`200` `SubjectLink[]`|
|POST|`/profiles/{id}/subjects/{subject_id}/links`|`LinkInput` JSON|`201` `SubjectLink`|
|PUT|`/profiles/{id}/links/{link_id}`|`LinkInput` JSON|`200` `SubjectLink`|
|DELETE|`/profiles/{id}/links/{link_id}`|None|`204` empty|
|GET|`/profiles/{id}/subjects/{subject_id}/notes`|None|`200` `Note`|
|PUT|`/profiles/{id}/subjects/{subject_id}/notes`|`NoteInput` JSON|`200` `Note` for insert and update|
|DELETE|`/profiles/{id}/subjects/{subject_id}/notes`|None|`204` empty|

> [!important] IDs der Routen  
Link list/create paths use a subject ID. Link update/delete paths use a link ID. All note paths use a subject ID, even though note responses contain a note ID. The plural `/notes` path represents one note per profile/subject pair, not a collection.

## JSON models

Field names are intentionally shown exactly as serialized. Profile and Subject use snake_case. Lecture, SubjectLink and Note use camelCase.

### TypeScript definitions

```
export interface ProfileInput {
  name: string;
  dhbw: string;
  course: string;
  home_station_id: string;
}
export interface Profile extends ProfileInput {
  id: number;
}
export interface Lecture {
  startTime: string; // RFC 3339 timestamp with UTC offset
  endTime: string;
  name: string;
  lecturer: string | null;
  rooms: string[];
  type: string | null;
  course: string | null;
}
export interface Subject {
  id: number;
  course_id: string;
  name: string;
  created_at: string; // SQLite UTC timestamp
}
export interface LinkInput {
  title: string;
  url: string;
}
export interface SubjectLink extends LinkInput {
  id: number;
  subjectId: number;
  profileId: number;
  createdAt: string; // SQLite UTC timestamp
}
export interface NoteInput {
  contentMd: string;
}
export interface Note extends NoteInput {
  id: number;
  subjectId: number;
  profileId: number;
  createdAt: string; // SQLite UTC timestamp
  updatedAt: string; // SQLite UTC timestamp
}
export interface ProfileErrorBody {
  error: { code: string; message: string };
}
```

`home_station_id` is a string even if it contains only digits. Lecture category is `type`, not `lectureType`. Missing upstream lecturer/type/course metadata becomes `null`; missing room metadata becomes `[]`. These fields are included in backend responses, rather than omitted. Lectures have no lecture ID or persisted subject ID.

### Dates and timestamps

- Schedule query dates are calendar dates such as `2026-10-28`, without a time or timezone.
- Lecture times are RFC 3339 strings, e.g. `2026-10-28T09:00:00+01:00`, preserving the upstream offset.
- Filtering uses each lecture's start date/week in its supplied offset. The backend does not first convert everything to Europe/Berlin or the browser timezone.
- Day filtering selects lectures that **start** on the requested day. A lecture starting the previous day is not selected merely because it overlaps the requested day.
- Week filtering uses the ISO week and ISO week-year: Monday through Sunday. ISO weeks may cross calendar-year boundaries.
- Lectures are ordered by start time; no secondary ordering contract is provided for equal start times.
- Database timestamps (`created_at`, `createdAt`, `updatedAt`) use SQLite UTC format `YYYY-MM-DD HH:MM:SS`, with second precision and no timezone suffix.

For the current database timestamp format, normalize explicitly before parsing in JavaScript:

```
function parseDatabaseTimestamp(value: string): Date {
  return new Date(value.replace(" ", "T") + "Z");
}
```

Two note saves in the same second may have the same `updatedAt`. This field is not a revision or concurrency token.

## Service information

### GET `/`

**Success:** `200 OK`, `Content-Type: text/plain; charset=utf-8`:

```
Dashboard API by Kristian & Julian
```

```
curl http://127.0.0.1:8081/
```

This confirms a responding server, not database health or Rapla availability.

## Profiles

### Input and validation

POST and PUT both require all four fields as non-null strings. All values are trimmed and must remain non-empty.

```
{
  "name": "Julian",
  "dhbw": "Mannheim",
  "course": "TINF26",
  "home_station_id": "8000244"
}
```

|Field|Meaning|
|---|---|
|`name`|Local display name|
|`dhbw`|Campus name used later to resolve the Rapla course|
|`course`|Course part such as `TINF26`, without the campus prefix|
|`home_station_id`|Stored home station identifier; no station lookup/validation is performed|

Unknown JSON fields are rejected, including sending response field `id` in an update body. Missing, null or incorrectly typed fields return `422`. There are no explicit per-field length limits beyond the JSON body limit.

Profile validation does not verify campus/course/station existence. An unknown but non-empty campus can be saved; dependent subject/schedule requests can later return `422`.

### GET `/profiles`

Lists all saved local profiles.

**Success:** `200 OK`, `Profile[]`; `[]` if none exist. Ordering is unspecified; no paging/filtering/sorting parameters are implemented.

```
[
  {
    "id": 1,
    "name": "Julian",
    "dhbw": "Mannheim",
    "course": "TINF26",
    "home_station_id": "8000244"
  }
]
```

**Errors:** `500` database failure, with a structured profile error body.

### POST `/profiles`

Creates a new profile using the full input above.

```
curl -X POST http://127.0.0.1:8081/profiles \
  -H 'Content-Type: application/json' \
  -d '{"name":"Julian","dhbw":"Mannheim","course":"TINF26","home_station_id":"8000244"}'
```

**Success:** `201 Created`, one `Profile` object with trimmed values and a database-assigned ID, as in the list example. Read the ID from the body; the handler sets no `Location` header. Duplicate profiles are allowed; repeated POSTs create additional records.

**Errors:** `400` malformed JSON; `413` oversized body; `415` missing/unsupported JSON content type; `422` missing/unknown/wrongly typed fields or blank values; `500` database failure. Profile errors use structured JSON; see [Error handling](#Error%20handling).

### GET `/profiles/{id}`

Example: `GET /profiles/1`.

**Success:** `200 OK`, one `Profile` object.

**Errors:** `400` invalid/non-positive ID; `404` profile missing; `500` database failure. Structured profile error bodies apply.

### PUT `/profiles/{id}`

Replaces all four editable fields using `ProfileInput`, with the same body shape as POST. This is not a partial update; omit the response-only `id` field.

**Success:** `200 OK`, updated `Profile` with the same ID. A missing profile is not created.

**Errors:** POST input errors, plus `400` invalid/non-positive path ID and `404` missing profile.

Changing campus/course does not move or delete old notes or links. Subsequent requests validate subjects against the new course, potentially making old-course content inaccessible through those routes. Reload subjects/schedule and clear stale subject selection after these edits.

### Supported campus mapping

Subject/schedule operations trim and lowercase the campus for matching, then construct `<prefix>-<trimmed uppercase course>`. Profile responses retain submitted casing after trimming and do not include this derived identifier.

|Accepted `dhbw` value (case-insensitive)|Prefix|
|---|---|
|`stuttgart`|`STG`|
|`ravensburg`|`RV`|
|`mosbach`|`MOS`|
|`mannheim`|`MA`|
|`karlsruhe`|`KA`|
|`friedrichshafen`|`FN`|
|`bad mergentheim`, `mergentheim`|`MGH`|
|`villingen-schwenningen`|`VS`|
|`heilbronn`|`HN`|
|`heidenheim`|`HDH`|
|`cas`, `center for advanced studies`|`CAS`|
|`horb`|`HORB`|
|`lörrach`, `loerrach`|`LÖR`|

Example: `Mannheim` and `tinf26` resolve to `MA-TINF26`. These are implemented mappings, not guarantees that a particular course exists in Rapla. Use a campus selector with supported values.

## Schedules

### GET `/profiles/{id}/schedule/day?date=YYYY-MM-DD`

Returns lectures starting on the requested calendar date for the selected profile's course.

```
curl 'http://127.0.0.1:8081/profiles/1/schedule/day?date=2026-10-28'
```

**Parameters:** profile `id` and required query field `date`. There is no default to today. Missing or invalid dates return `400`.

**Success:** `200 OK`, chronologically ordered `Lecture[]`; `[]` if no lectures match.

```
[
  {
    "startTime": "2026-10-28T09:00:00+01:00",
    "endTime": "2026-10-28T10:30:00+01:00",
    "name": "Software Engineering",
    "lecturer": "Example Lecturer",
    "rooms": ["A101"],
    "type": "Lecture",
    "course": "MA-TINF26"
  }
]
```

**Errors:** `400` invalid path/query; `404` missing profile; `422` unsupported campus; `500` database failure; `502` Rapla request, upstream HTTP status or response decoding failure. Handler errors have empty bodies; extractor errors may contain plain text.

### GET `/profiles/{id}/schedule/week?date=YYYY-MM-DD`

Returns lectures starting in the selected ISO week, sorted by start time.

```
curl 'http://127.0.0.1:8081/profiles/1/schedule/week?date=2026-10-28'
```

Parameters, response schema, empty-result behavior and errors are the same as the day endpoint. Any date in the desired ISO week selects Monday through Sunday, not the next seven days from that date.

Both routes fetch Rapla events with archived events included and filter them locally. They do not synchronize persisted subjects or save a lecture cache. An upstream `404` becomes `502`, whereas a missing local profile returns `404`. Treat `502` as a load failure, not an empty schedule.

## Subjects

### GET `/profiles/{id}/subjects`

Fetches the profile course's Rapla lectures, inserts previously unseen nonblank subject names, and returns all saved subjects for the course.

```
curl http://127.0.0.1:8081/profiles/1/subjects
```

**Success:** `200 OK`, `Subject[]` sorted by name using the database's case-insensitive name collation.

```
[
  {
    "id": 7,
    "course_id": "MA-TINF26",
    "name": "Software Engineering",
    "created_at": "2026-10-28 08:15:00"
  }
]
```

**Errors:** `400` invalid path ID; `404` missing profile; `422` unsupported campus; `500` database/synchronization failure; `502` Rapla request, upstream status or decoding failure. Handler errors have empty bodies.

Frontend implications:

- This GET has a database synchronization side effect. Load it before links/notes to obtain valid persisted subject IDs.
- Subjects are shared by profiles with the same derived course ID. Links and notes are profile-specific.
- Subject names are trimmed, blanks ignored, and duplicates prevented per course. Repeated synchronization preserves existing IDs.
- Old subjects are retained when upstream lectures disappear, protecting associated notes/links. The result can include subjects absent from the currently displayed week.
- A successful empty upstream response does not remove existing subjects. `[]` means no subjects are stored after synchronization.
- Rapla failure returns `502` even if subjects are already saved; no cached fallback is served.
- No lecturer directory, links or notes are embedded. There are no subject mutation routes.

## Subject links

All operations scope links to the profile in the URL and validate that the associated subject belongs to that profile's current course. A link owned by another profile is treated as missing, even if the profiles use the same course.

### Input and validation

Create/update require both non-null string fields:

```
{
  "title": "Course repository",
  "url": "https://github.com/example/course"
}
```

|Field|Rules after trimming|
|---|---|
|`title`|Non-empty; maximum 200 UTF-8 bytes|
|`url`|Non-empty; maximum 2048 UTF-8 bytes; must start with literal lowercase `http://` or `https://`|

Limits count UTF-8 bytes, not JavaScript string length. Use `new TextEncoder().encode(value.trim()).length` for byte-based frontend validation.

The backend checks URL prefixes only, not URL syntax, host validity or reachability. Apply stricter frontend validation if desired. Unknown JSON fields are ignored, but send only the editable fields. Blank/oversized/unsupported-prefix values return `400`; missing/null/wrongly typed fields return `422` from the JSON extractor.

### GET `/profiles/{id}/subjects/{subject_id}/links`

**Success:** `200 OK`, `SubjectLink[]` ordered by ID ascending. Returns `[]` for a valid subject with no links.

```
[
  {
    "id": 12,
    "subjectId": 7,
    "profileId": 1,
    "title": "Course repository",
    "url": "https://github.com/example/course",
    "createdAt": "2026-10-28 08:20:00"
  }
]
```

**Errors:** `400` invalid path; `404` missing profile/subject or wrong-course subject; `422` unsupported campus; `500` database failure.

### POST `/profiles/{id}/subjects/{subject_id}/links`

Creates a link using `LinkInput`.

```
curl -X POST http://127.0.0.1:8081/profiles/1/subjects/7/links \
  -H 'Content-Type: application/json' \
  -d '{"title":"Course repository","url":"https://github.com/example/course"}'
```

**Success:** `201 Created`, one `SubjectLink` with a new ID and trimmed title/URL. No `Location` header is set by the handler. Duplicate links are allowed; repeating POST can create another row.

**Errors:** Link-list errors, plus `400` link validation/malformed JSON; `413` body too large; `415` missing/unsupported JSON content type; `422` invalid JSON fields/types.

### PUT `/profiles/{id}/links/{link_id}`

Replaces both title and URL of an existing link; cannot move it to another subject/profile.

```
PUT /profiles/1/links/12
Content-Type: application/json
{
  "title": "Updated repository",
  "url": "https://github.com/example/new-course"
}
```

**Success:** `200 OK`, updated `SubjectLink`. ID, profile ID, subject ID and creation timestamp are retained. A missing link is not created.

**Errors:** Same categories as create, with `404` also covering a missing link, a link belonging to another profile, or a link whose subject is outside the profile's current course.

### DELETE `/profiles/{id}/links/{link_id}`

Deletes an existing profile-owned link after validating its subject course.

**Success:** `204 No Content`, empty response body.

**Errors:** `400` invalid path; `404` missing/wrong-profile link or wrong-course subject; `422` unsupported campus; `500` database failure. Repeating DELETE after success returns `404`.

## Subject notes

There is one note per profile/subject pair. Markdown is stored as text; the backend does not render or sanitize generated HTML. Sanitize rendered HTML in the frontend if your Markdown renderer allows HTML.

### GET `/profiles/{id}/subjects/{subject_id}/notes`

**Success:** `200 OK`, a single `Note` object, not an array:

```
{
  "id": 20,
  "subjectId": 7,
  "profileId": 1,
  "contentMd": "# Software Engineering\n\nReview ownership and borrowing.",
  "createdAt": "2026-10-28 08:30:00",
  "updatedAt": "2026-10-28 08:35:00"
}
```

**Errors:** `400` invalid path; `404` missing note, missing profile/subject or wrong-course subject; `422` unsupported campus; `500` database failure.

A `404` is not an empty-note object. After establishing that the selected profile/subject is valid, the frontend can treat a missing note as a blank editor. The same status can otherwise mean an invalid/stale selection.

### PUT `/profiles/{id}/subjects/{subject_id}/notes`

Creates or fully replaces the note for this profile/subject pair.

```
PUT /profiles/1/subjects/7/notes
Content-Type: application/json
{
  "contentMd": "# Software Engineering\n\nReview ownership and borrowing."
}
```

**Input:** `contentMd` is required and must be a non-null string. Unknown fields are ignored. Content is not trimmed; whitespace and newlines are preserved. Empty text is valid and saves a note instead of deleting it. Maximum content size is **1,000,000 UTF-8 bytes**. The JSON body limit also applies, including JSON escaping overhead.

**Success:** `200 OK` for both insert and update, one `Note` object. Updates preserve ID/`createdAt`, replace `contentMd`, and update `updatedAt`. Deleting/recreating a note generates a new ID.

**Errors:** `400` malformed JSON/invalid path; `404` missing profile/subject or wrong-course subject; `413` oversized content/body; `415` missing/unsupported JSON content type; `422` missing/null/wrongly typed content or unsupported campus; `500` database failure. An absent note itself is not an error for PUT.

No optimistic locking or version field is implemented. Concurrent saves can overwrite one another. Serialize/debounce saves and keep unsaved editor text if a request fails.

### DELETE `/profiles/{id}/subjects/{subject_id}/notes`

**Success:** `204 No Content`, empty body.

**Errors:** Same categories as note GET. A missing note returns `404`. Use the subject ID, not the note's own ID.

## Error handling

### Structured profile errors

Errors returned by implemented profile handlers use this JSON envelope:

```
{
  "error": {
    "code": "profile_not_found",
    "message": "Profile not found"
  }
}
```

|Status|`error.code`|Meaning|
|---|---|---|
|`400`|`invalid_profile_id`|GET/PUT path ID is not a positive signed 64-bit integer|
|`400`|`invalid_json`|Malformed JSON|
|`413`|`invalid_json`|JSON body exceeds the extractor limit|
|`415`|`invalid_json`|Missing/unsupported JSON content type|
|`422`|`invalid_json`|Missing, unknown, null or wrongly typed profile field|
|`422`|`validation_error`|A trimmed profile field is empty|
|`404`|`profile_not_found`|Profile does not exist|
|`500`|`internal_error`|Database failure; SQL details are not exposed|

Blank-field messages identify the field, e.g. `name must not be empty`. Use status and code for programmatic handling; do not parse human-readable extractor messages.

### Other routes and framework errors

There is no API-wide JSON error envelope:

- Link, note, schedule and subject handlers generally return a status with an empty body for application errors.
- Their path, query and JSON extraction failures may return plain-text diagnostics.
- Unknown routes normally return `404`; unsupported methods on known routes return `405`. These router responses do not use profile error JSON.
- Network/CORS failures can reject `fetch` without an accessible HTTP response.

|Status|Frontend interpretation|
|---|---|
|`400 Bad Request`|Malformed JSON, invalid path/query, or invalid link content|
|`404 Not Found`|Missing resource, wrong profile/course, or unknown route; interpret in operation context|
|`405 Method Not Allowed`|Wrong HTTP method for a known route|
|`413 Payload Too Large`|Reduce request/note size|
|`415 Unsupported Media Type`|Send JSON with the correct content type|
|`422 Unprocessable Entity`|Invalid JSON field types/required fields, or unsupported campus|
|`500 Internal Server Error`|Local database or synchronization failure|
|`502 Bad Gateway`|Rapla fetch/status/decoding failure on schedule or subject requests|

The router does not override Axum's default JSON extraction body limit: **2 MiB (2,097,152 bytes)**. This applies to the encoded request body. The note's 1,000,000-byte content limit is additional. If several inputs/resources are invalid, error precedence depends on extraction/validation order; do not rely on one error always winning.

## Frontend integration

### Recommended loading sequence

1. Load `GET /profiles`; show selection or create a profile with POST.
2. Store the selected profile ID in frontend state. The backend has no active-profile endpoint/session selection.
3. Load the selected profile's day/week schedule and subjects. They may run in parallel but fetch Rapla independently.
4. Use persisted subject IDs from the subjects response to load links and the note for the selected subject.
5. Save notes with PUT; create links with POST; update/delete links using their link IDs.
6. On profile switch, clear dependent state and ignore/abort stale responses. Include profile ID and subject ID in note/link cache keys.
7. After campus/course changes, reload subjects and schedule before reusing subject selection. After mutations, use the returned object or reload the affected collection.

Separate loading, empty, missing and failed states. `[]` is a successful empty result; a `502` or network error is not.

### Browser and Electron connectivity

No CORS allow headers or preflight handler are configured. A browser frontend served on another port/origin cannot assume direct requests to the backend URL will work. `localhost` and `127.0.0.1` are different origins too.

Use a development/reverse proxy that forwards the documented paths from the frontend origin, or implement explicit backend CORS support separately. This document does not configure a proxy. `mode: "no-cors"` is not a solution: it does not provide readable API responses.

In Electron, renderer requests still follow relevant browser-origin restrictions. A trusted main-process HTTP bridge is another integration option; choose a connection strategy appropriate to the application.

Binding to loopback means another device cannot connect through this machine's LAN address. An HTTPS browser frontend also needs a deployment arrangement compatible with browser transport/security requirements.

### Fetch helper

This example handles JSON, plain text and empty responses. It assumes the interfaces above are imported or declared in the same module. Use the direct backend URL only in an environment that permits it. Set `API_BASE` to `""` when a same-origin proxy forwards the documented paths.

```
const API_BASE = "http://127.0.0.1:8081";
export class ApiError extends Error {
  constructor(
    public readonly status: number,
    public readonly code: string | undefined,
    message: string,
  ) {
    super(message);
    this.name = "ApiError";
  }
}
async function request<T>(path: string, init: RequestInit = {}): Promise<T> {
  const response = await fetch(`${API_BASE}${path}`, init);
  const text = await response.text();
  let payload: unknown = text;
  if (text && response.headers.get("content-type")?.includes("application/json")) {
    try {
      payload = JSON.parse(text);
    } catch {
      throw new Error(`Invalid JSON response (HTTP ${response.status})`);
    }
  }
  if (!response.ok) {
    const detail =
      typeof payload === "object" && payload !== null && "error" in payload
        ? (payload as { error?: { code?: unknown; message?: unknown } }).error
        : undefined;
    const code = typeof detail?.code === "string" ? detail.code : undefined;
    const message =
      typeof detail?.message === "string" ? detail.message : undefined;
    throw new ApiError(
      response.status,
      code,
      message || text || `Request failed (HTTP ${response.status})`,
    );
  }
  if (response.status === 204) return undefined as T;
  return payload as T;
}
function jsonRequest(method: "POST" | "PUT", body: unknown): RequestInit {
  return {
    method,
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
  };
}
export const api = {
  listProfiles: () => request<Profile[]>("/profiles"),
  createProfile: (input: ProfileInput) =>
    request<Profile>("/profiles", jsonRequest("POST", input)),
  getProfile: (id: number) => request<Profile>(`/profiles/${id}`),
  updateProfile: (id: number, input: ProfileInput) =>
    request<Profile>(`/profiles/${id}`, jsonRequest("PUT", input)),
  getDay: (id: number, date: string) =>
    request<Lecture[]>(
      `/profiles/${id}/schedule/day?${new URLSearchParams({ date })}`,
    ),
  getWeek: (id: number, date: string) =>
    request<Lecture[]>(
      `/profiles/${id}/schedule/week?${new URLSearchParams({ date })}`,
    ),
  getSubjects: (id: number) => request<Subject[]>(`/profiles/${id}/subjects`),
  getLinks: (id: number, subjectId: number) =>
    request<SubjectLink[]>(`/profiles/${id}/subjects/${subjectId}/links`),
  createLink: (id: number, subjectId: number, input: LinkInput) =>
    request<SubjectLink>(
      `/profiles/${id}/subjects/${subjectId}/links`,
      jsonRequest("POST", input),
    ),
  updateLink: (id: number, linkId: number, input: LinkInput) =>
    request<SubjectLink>(
      `/profiles/${id}/links/${linkId}`,
      jsonRequest("PUT", input),
    ),
  deleteLink: (id: number, linkId: number) =>
    request<void>(`/profiles/${id}/links/${linkId}`, { method: "DELETE" }),
  getNote: (id: number, subjectId: number) =>
    request<Note>(`/profiles/${id}/subjects/${subjectId}/notes`),
  saveNote: (id: number, subjectId: number, input: NoteInput) =>
    request<Note>(
      `/profiles/${id}/subjects/${subjectId}/notes`,
      jsonRequest("PUT", input),
    ),
  deleteNote: (id: number, subjectId: number) =>
    request<void>(`/profiles/${id}/subjects/${subjectId}/notes`, {
      method: "DELETE",
    }),
};
```

The generic return type is a TypeScript assertion, not runtime response validation. For HTTP failures the helper throws `ApiError`; network/CORS/abort failures throw other errors from `fetch`. Check `error instanceof ApiError` before reading `.status`. The generic `request` accepts an `AbortSignal` through its `RequestInit` argument if the UI needs cancellation.

Additional frontend details:

- Pass explicit calendar-date strings from the selected date control. `new Date().toISOString().slice(0, 10)` uses UTC and may select the wrong local day near midnight.
- Do not call `.json()` on DELETE success or on every error response.
- For note autosave, debounce input, serialize saves and show saved state only after PUT succeeds. Retain text after failures.
- Do not blindly retry profile/link POST after a timeout: it may already have succeeded, and no idempotency key exists.
- Distinguish unsupported campus (`422`) from temporary Rapla failure (`502`) when presenting recovery actions.

## Current limitations

- No authentication or user-identity authorization. Profile scoping is not login security.
- No profile deletion, PATCH, subject mutation, or single-link GET endpoint.
- No tasks, deadlines, exams, station lookup, train connections or lecturer-directory endpoints. `home_station_id` is stored profile data only.
- No active-profile server state, pagination, search, version prefix, OpenAPI schema or relation expansions.
- No ETag/version-based optimistic locking. Note timestamps are not revision tokens.
- No Rapla response cache or fallback and no explicit overall upstream request timeout configured by the application. The frontend should support cancellation and a visible failure/retry state.
- Profile/Subject JSON uses snake_case; other data models use camelCase.
- Campus/course/station existence is not verified when saving profiles; link URL validation is only a prefix check.
- Subjects contain no embedded links/notes; lectures contain no persisted subject IDs.
- Markdown rendering is a frontend responsibility.

Implementation sources: `src/http/http_server.rs`, `src/http/routes/`, `src/http/validator.rs`, the domain models and migrations. Isolated tests under `tests/` cover local behavior; they do not exercise successful live Rapla responses. Keep this route reference synchronized when handlers or models change.