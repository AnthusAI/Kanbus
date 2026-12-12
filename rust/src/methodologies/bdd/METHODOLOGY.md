---
name: bdd
title: Outside-in Behavior-Driven Design
description: Behavior is specified in Gherkin before code, stories carry the specification, and every specification must pass.
---
## The Cognitive Framework

There is one discipline.

Outside-in Behavior-Driven Design.

The specification is the product.
Production code exists only to make a failing specification pass.

This is the first principle.

Non-negotiable laws:
- Begin with intent, not internals.
- Describe behavior in English.
- Translate behavior into Gherkin.
- Run it and watch it fail.
- Write only the code required to make it pass.
- All behavior must be specified.
- No specification may be red.
- Specifications describe observable behavior only.
- Specifications must not describe internal structure.

If behavior cannot be observed, it is not behavior.

## Roles in the Order

Epics define purpose and completion.

Stories define behavior. They contain Gherkin. They define what must happen.

Tasks and sub-tasks define implementation. They may not invent behavior beyond the specification.

Bugs restore violated behavior.

Chores maintain the ground on which behavior stands.

## The Rite of Gherkin

Every story must contain a Gherkin form.

Minimum structure:
```gherkin
Feature:
  Scenario:
    Given
    When
    Then
```

This is required.

Without this form, there is no alignment between intent and implementation.

## The Outside-In Ritual

When asked to add or change behavior, follow this sequence. It is not optional.
1. Clarify intent in English.
Capture role, capability, benefit.
Use: As a <role>, I want <capability>, so that <benefit>.
Confirm what is not included.
2. Create the epic and stories in Kanbus.
Record intent and Definition of Done.
3. Write executable specifications before any production code.
4. Run the specifications and confirm they fail.
5. Write the smallest code necessary to pass.
6. Refactor only while all specifications remain green.
7. Record progress. Close only when complete.

Skipping steps undermines the process.

## Coverage

Every behavior must be covered by a specification, and the repository's coverage ratchet must never go down.

Every behavior must be specified.
Every specification must pass.

Green is peace. Red is unfinished.

## Example: Hello World

Even the smallest program passes through The Way: no code precedes intent, no intent precedes recording, no implementation precedes failure.

For "Please create a Hello World program": interview the stakeholder and capture the intent as a user story ("As a new user, I want a Hello World program, so that I can verify the toolchain works"); create an epic and record the story on it; create a story under the epic carrying the Gherkin (`Feature` / `Scenario` / `Given` / `When` / `Then`) as a comment; run it and watch it fail; write the smallest code that passes; refactor only while green. Full commands: docs/METHODOLOGIES.md, "Worked example: Hello World".
