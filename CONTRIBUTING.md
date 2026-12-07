# Contributing

Thanks for choosing to contribute!

The following are a set of guidelines to follow when contributing to this project.

## Code of Conduct

This project adheres to the Adobe [code of conduct](../CODE_OF_CONDUCT.md). By participating,
you are expected to uphold this code. Please report unacceptable behavior to
[Grp-opensourceoffice@adobe.com](mailto:Grp-opensourceoffice@adobe.com).

## Have a Question?

Start by filing an issue. The existing committers on this project work to reach
consensus around project direction and issue solutions within issue threads
(when appropriate).

## Contributor License Agreement

All third-party contributions to this project must be accompanied by a signed contributor
license agreement. This gives Adobe permission to redistribute your contributions
as part of the project. [Sign our CLA](https://opensource.adobe.com/cla.html). You
only need to submit an Adobe CLA one time, so if you have submitted one previously,
you are good to go!

## Code Reviews

All submissions should come in the form of pull requests and need to be reviewed
by project committers. Read [GitHub's pull request documentation](https://help.github.com/articles/about-pull-requests/)
for more information on sending pull requests.

Code submissions will need to pass all automated tests in place at the time of submission.
These include such things as Rust code format, Clippy/lint checks, and unit test coverage.

We encourage you to raise an issue in GitHub before starting work on a major addition to the crate.
This will give us an opportunity to discuss API design and avoid duplicate efforts.

### Workflow approval for external contributions

GitHub's built-in workflow approval replaces the `safe to test` label. Pull requests
from external contributors' forks may display **Awaiting approval** instead of running
checks immediately. A maintainer with write access must review the changes, especially
workflow changes, and select **Approve workflows to run**. If GitHub requests approval
again after an update, review the new changes before approving.

Approval allows the workflows to run; it does not expose repository secrets to fork
pull requests. Tests still run, but Codecov uploads are skipped for fork and Dependabot
pull requests. CI and PR title validation use `pull_request`, not `pull_request_target`;
the release workflow runs only on pushes to `main`.

Maintainers must configure this policy outside the workflow YAML:

1. Before merging the removal of the label-based gates, open
   [Settings > Actions > General](https://github.com/adobe/xmp-toolkit-rs/settings/actions).
2. Under **Approval for running fork pull request workflows from contributors**
   (also called **Fork pull request workflows from outside collaborators**), select
   **Require approval for all external contributors** and click **Save**.
   The first-time-contributor options do not cover returning external contributors.
3. After merging, confirm that a fork pull request from an external contributor waits
   for approval and runs the full CI suite once approved. The obsolete `safe to test`
   label can then be deleted from the repository.

See [GitHub's workflow approval documentation](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/approve-runs-from-forks).

## From Contributor to Committer

We love contributions from our community! If you'd like to go a step beyond contributor
and become a committer with full write access and a say in the project, you must
be invited to the project. The existing committers employ an internal nomination
process that must reach lazy consensus (silence is approval) before invitations
are issued. If you feel you are qualified and want to get more deeply involved,
feel free to reach out to existing committers to have a conversation about that.

## Security Issues

Security issues shouldn't be reported on this issue tracker. Instead,
[file an issue to our security experts](https://helpx.adobe.com/security/alertus.html).
