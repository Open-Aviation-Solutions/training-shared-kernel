# training-shared-kernel

A Rust library of the part of a pilot's competency-based training that a
training app and each licensing authority's rules agree on. An instructor
trains a trainee against an authority's competency standards: a course's
lessons plan performance criteria, each lesson's training record grades them
against a standard on a grading scale, and the instructor certifies the
trainee competent when the records show it. Each authority words its
standards, scales and assessments under its own regulations. This crate holds
the neutral models of that training, and the interface through which an
authority supplies its own.

It is for developers of training software who want a State's rules to be
supplied to the app, not built into it. It is written first for the
[Open Aviation Solutions](https://github.com/Open-Aviation-Solutions) tools:
[pilot-training](https://github.com/Open-Aviation-Solutions/pilot-training) is
to use it, and [au-casa](https://github.com/Open-Aviation-Solutions/au-casa) to
implement it for CASA, Australia's authority. The design is recorded in
pilot-training's
[ADR 0002](https://github.com/Open-Aviation-Solutions/pilot-training/blob/main/ADRs/0002-training-kernel-model-and-trait.md).

## Status

Written, and not yet released: its first release is to be `0.1.0`
([#1](https://github.com/Open-Aviation-Solutions/training-shared-kernel/issues/1)). Until `1.0` a breaking release is a minor
version, so take it by a caret range, as
[`INSTRUCTIONS.md`, "Consumers"](INSTRUCTIONS.md#consumers) sets out.

What it holds, in two modules:

- **`model`**: the competency model (performance criteria, nested in groups
  whose levels the authority names, with the conditions and knowledge attached
  to a group, each item with its stable id and text); a course's lessons, with
  the criteria each plans and the standard required, or a solo mark; the
  trainee's enrolment in a course; a training record of one lesson, citing the
  source versions it was graded against, with the flight it was trained on
  (referenced by icao-shared-kernel's `Flight` id, with its aircraft) and its
  assessments, whose grades hold a standard required only where the lesson
  plans one; and a certification of competence.
- **`authority`**: the trait an authority implements (its sources, and in each
  its competency model, grading scales and courses; its assessment types; on
  which separate flights each criterion's final standard was met; and whether the final standard of each group of criteria whose competence the
  instructor certifies has been met on two separate flights, the precondition
  for the instructor's certification).

What it does not hold:

- Any one State's rules. CASA's are to be in au-casa, and the kernel names
  none of CASA's levels.
- Data: the competency standards and courses are an authority's data, read
  through the authority.
- Storage: no repositories, databases or file formats. How a record is stored
  is the application's.
- A user interface.

## What it is not

It is not the regulations. Competence is the instructor's to assess and
certify; this crate records that certification and does not infer it, and
nothing in it changes an instructor's responsibility under
their State's regulations.

## Other repositories

- **[pilot-training](https://github.com/Open-Aviation-Solutions/pilot-training)**:
  the training app, whose use cases work over this crate's models and call
  each authority through its trait.
- **[au-casa](https://github.com/Open-Aviation-Solutions/au-casa)**: CASA's
  rules, which are to implement this crate's trait.
- **[icao-shared-kernel](https://github.com/Open-Aviation-Solutions/icao-shared-kernel)**:
  ICAO's terms, including the authority's identity, which this crate
  depends on.

## Reporting a problem, and contributing

Report a problem, or propose a change, in this repository's
[issues](https://github.com/Open-Aviation-Solutions/training-shared-kernel/issues).

## Development

Requires a Rust toolchain, a C linker (`build-essential` on Debian/Ubuntu),
`git`, `curl` and `tar`. The first `make check` downloads
[addlicense](https://github.com/google/addlicense)'s release binary into
`.bin/`, and checks it against the checksum pinned in the `Makefile`.

```sh
make help            # list targets
make dev             # build
make test            # run the test suite
make check           # clippy, format check, licence headers, tests
```

## Licence

[Mozilla Public License 2.0](LICENSE). Each source file carries the licence's
notice.
