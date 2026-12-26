# training-shared-kernel — Working Instructions

The training shared kernel, in Rust: the part of a pilot's competency-based
training that
[pilot-training](https://github.com/Open-Aviation-Solutions/pilot-training) and
each licensing authority's rules (CASA's, in
[au-casa](https://github.com/Open-Aviation-Solutions/au-casa)) agree on. It is
decided in pilot-training's
[ADR 0001](https://github.com/Open-Aviation-Solutions/pilot-training/blob/main/ADRs/0001-architecture-and-shared-crates.md)
(decision 7) and
[ADR 0002](https://github.com/Open-Aviation-Solutions/pilot-training/blob/main/ADRs/0002-training-kernel-model-and-trait.md);
read them before changing what the crate holds.

## Purpose and scope

The crate holds, in one crate and two modules:

- **`model`**: what is trained and graded, in neutral terms: the competency
  model (performance criteria and their sub-items, nested in groups whose
  levels the authority names, with conditions and knowledge attached to a
  group, held for display; each item with its stable id and text); a grading
  scale, whose levels run from the lowest to the highest, one of them the final
  standard, not necessarily the highest, and which answers whether one of its
  levels is below another
  ([#11](https://github.com/Open-Aviation-Solutions/training-shared-kernel/issues/11));
  a course's lessons, with the criteria each plans and the standard required, or
  a solo mark; the trainee's enrolment in a course; a training record of one lesson,
  citing the source versions it was graded against, with its subject (the
  flight, referenced by icao-shared-kernel's `Flight` id, never embedded, and
  its aircraft) and its assessments; and a certification of competence.
  A grade's standard required is optional. The grade of an item the lesson
  plans a standard for holds that one. A criterion the instructor added holds
  none in a new record; a level is accepted there only so that older records
  can be read, and is not to be shown or gone by
  ([#13](https://github.com/Open-Aviation-Solutions/training-shared-kernel/issues/13)).
  An item of a lesson planned as solo, flown dual, may hold a standard the
  instructor chose, or none
  ([pilot-training#53](https://github.com/Open-Aviation-Solutions/pilot-training/issues/53)).
  A record is dual or solo as the lesson was flown, not as the lesson plans
  it: `TrainingRecord::check` refuses neither difference, a dual record of a
  lesson planned as solo being checked with no planned standard, and
  `TrainingRecord::differs_from_plan` says which it is, for an application to
  warn with. The kernel warns of nothing itself
  ([#7](https://github.com/Open-Aviation-Solutions/training-shared-kernel/issues/7)).
- **`authority`**: the trait an authority implements to supply its rules: its
  identity and its sources; per source, its competency model, grading scales
  and courses; its assessment types; for each criterion the records grade, the
  separate flights on which its final standard was met, by training record, and
  whether that is on two of them; and whether the final standard of each group
  of criteria whose competence the instructor certifies has been met on two
  separate flights (CASA's instance of the rule is AC 61-09 2.3.4), the
  precondition for the instructor's certification, not the certification
  itself. The answer for a criterion certifies nothing: it is what a certified
  group's is counted from, so that an app counts no flights of its own. Neither
  has a default, which would put one State's rule in the kernel.

The kernel names none of an authority's levels: a competency model names
its own (`CompetencyModel::levels`), and an authority's terms (its assessment
types) are given by id and name through the trait. The models that hold an
invariant (`CompetencyModel`, `GradingScale`, `Course`) check it in their
constructor and keep their fields private; the rest are plain structs with
public fields.

Out of scope (do not add here): data (the competency standards, courses and
grading scales are an authority's data, read through the authority; ADR 0001,
decision 7), any one State's rules, names or regulations (CASA's are
au-casa's; the kernel names none of CASA's levels), ICAO's terms themselves
(`icao-shared-kernel`'s), storage and stored formats (the application's), and
any user interface.

## Conventions

- **Discuss before implementing** non-trivial design changes.
- **Regulatory terms only**: names and terminology must be verifiable against
  the regulation or guidance they come from (ICAO's PANS-TRG, Doc 9868, for
  competency-based training in general; an authority's own for an example or
  a test that quotes it). A name that no regulation uses is not introduced
  unless the owner settles it on an issue.
- **The MPL notice heads each file** in `src/`, `tests/`, the `Makefile`,
  `Cargo.toml` and the workflows (the licence's Exhibit A, in that file's
  comment syntax); `addlicense -l mpl <file>` adds it. `make license-check`,
  part of `make check`, runs `addlicense -check` over the tracked files, which
  fails on a Rust, TOML or YAML file with no licence header, though it does not
  check that the header is the MPL's wording. It does not check the
  `Makefile`, which it does not recognise.

## Consumers

`pilot-training` depends on this crate, and `au-casa` implements its trait, in
a `training` module behind its `training` Cargo feature.

Choose the best API, not the compatible one: while the crate is on `0.x`, a
breaking change is fine, landed with a matching PR in each consumer.

While on `0.x`, a breaking release bumps the minor version (`0.2.0`), and a
compatible one the patch. Breaking includes a change to the API and any change
that could alter what a consumer derives from the crate. Consumers take the
crate by a caret range (`^0.1.0`), not pinned exactly, so that a build with
several of them (au-casa, its sibling country crates and an app using them)
has one copy of the crate and its types are the same in each; a cargo update
then takes up patches but not a breaking release, which each consumer moves to
in a pull request of its own (decided on
[au-casa#24](https://github.com/Open-Aviation-Solutions/au-casa/issues/24)).

## Releasing

Bump `version` in `Cargo.toml` in a pull request, and merge it: that is the
release. On each push to `main`, the Release workflow
(`.github/workflows/release.yml`) asks crates.io whether `Cargo.toml`'s version
is there yet. When it is not, it runs `make check`, publishes it through trusted
publishing (no crates.io token is kept in the repository), and tags the commit
`v<version>`. Don't push version tags by hand: nothing runs on them.

Only `main` can release. The publishing job runs in the `release` environment,
which GitHub allows only on `main`, and crates.io's trusted publisher accepts
only that environment; `main` changes only through a pull request with CI
passing.

### Setting it up

crates.io offers trusted publishing only for a crate that already exists, so
the first release is a person's, in this order:

1. **Publish the first version by hand**: `cargo publish` from `main`, once the
   crate itself is written, so that the first version is the real `0.1.0` and
   not a placeholder. Then tag the published commit on `main` by hand, since
   the workflow tags only a version it publishes itself:
   `git tag v0.1.0 <commit> && git push origin v0.1.0` (a lightweight tag, as
   the workflow makes).
2. **Set up GitHub**: create the `release` environment with a deployment rule
   allowing only the branch `main`, and protect `main` as
   `logbook-shared-kernel`'s is: a pull request, the `check` status required,
   admins included.
3. **Register the trusted publisher on crates.io**: the crate's Settings →
   Trusted Publishing, owner `Open-Aviation-Solutions`, repository
   `training-shared-kernel`, workflow `release.yml`, environment `release`.

Until steps 1 and 3 are done, the Release run goes red on each push to `main`:
it sees the version missing from crates.io and tries, and the
trusted-publishing exchange fails, so nothing is published. Until step 2 is
done, GitHub creates the `release` environment with no rule on it.

## Commands

`make help` lists the targets; `make check` (lint with `cargo clippy
--all-targets -- -D warnings`, format check, licence headers, tests) is what CI
and the Release workflow run.
