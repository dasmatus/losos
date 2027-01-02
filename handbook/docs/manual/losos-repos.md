---
title: LosOS Repos
sidebar_position: 4.6
slug: /manual/losos-repos
---

# LosOS Repos

![A repository in LosOS Repos: its files and README, with the Chat button and the clone address in the header.](../img/git-repository.png)

LosOS Repos is the box's own Git server. It keeps your repositories, takes
pushes and clones over HTTPS, and has pages for reading code, opening pull
requests and reviewing them.

Open it at `https://<name>.local/repos/`. `<name>` is the box's name, as on
the box's screen. You sign in with LosOS Login. The person who set up the
box is the owner, and their repositories are under `notshared`.

## Repositories

The first page lists your repositories, the ones shared with you and the
ones everyone on the box can read. **New repository** makes one and asks
who can see it. An empty repository shows the commands that push a first
branch to it.

**Invited**, under **Repos** in the sidebar, lists only the private
repositories other people [added you to](#choose-who-works-on-it). They stay
in the first page's list too.

A repository's pages are in the sidebar:

- **Code** shows the files of a branch, with the README under them. Pick
  another branch at the top, or open a file to read it with line numbers.
  Markdown files are shown as text with formatting. HTML and `style`
  attributes in them work too, and pictures and links are found from the
  file's own folder. Scripts, forms and `<style>` blocks are left out.
- **Pull requests** lists the open and the closed ones.
- **Commits** and **Branches** show the history. **Compare** on a branch
  shows what it has that the default branch has not.
- **Worktrees** lists the checkouts that push to the repository (see
  below).
- **Settings** renames the repository, changes its description and who
  can see it, and deletes it. Only the repository's owner and its admins see
  it.

![LosOS Repos's first page: the repositories, each with a badge for who can see it, and New repository.](../img/git-repos.png)

### Who can see a repository

Every repository has one of three settings, shown as a badge beside its
name:

- **Private**: you and the people you add. This is the default.
- **This box**: everyone with an account on the box, once they have signed
  in.
- **Public**: anyone who can reach the box, without signing in. They can
  read the code, the history and the pull requests, and clone it. Through
  an edge that is anyone on the internet.

Whatever the setting, only you and the people you add can push. Someone
who opens `/repos/` without signing in sees the public repositories and a
**Sign in** button.

![A repository's Settings: its name and description, Who can see it set to This box, and the AI review switch.](../img/git-settings.png)

### Choose who works on it

A repository's **Settings** have a **People** section. Type a part of a name
under **Add someone**: the field offers everyone with an account on this box,
and the people of the boxes [paired](../in-depth/hivemind.md#pairing) with it,
each with the name of their box. Pick one, choose what they may do and press
**Add**:

- **Read**: open a private repository and clone it.
- **Write**: push as well, and merge pull requests.
- **Administer**: change its settings too. Only for people of this box.

The list below the field shows everyone you added. Change what someone may do
there, or remove them. Their faces also stand beside the repository's name,
for everyone who may push to it; point at them to read the names. A chat address of a box that is not paired, such as
`eva@kitchenbox.local`, can be typed whole. How they then sign in is under
[People of other boxes](#people-of-other-boxes).

### Import from VCS

**Import from VCS** on the first page copies a repository from another site to
the box. Give it the address, such as `https://gitlab.com/group/name`, or only
`owner/name` for one on GitHub.

| From | What comes over |
|---|---|
| GitHub | The code, issues, pull requests, comments and labels |
| GitLab, also your own server | The same, with merge requests as pull requests |
| Codeberg, Forgejo and Gitea, also your own server | The same as from GitHub |
| Bitbucket | The code, pull requests and comments |
| Any other Git server | The code |

The code comes with every branch and tag. Dates and authors stay the same. The
reviews and the checks come with the pull requests that are open. Assignees, the
wiki and releases are not copied, and nothing changes on the other site.

Numbers stay the same too, so `#12` still means the same issue. GitLab counts
merge requests on their own, and here each number exists once. When a GitLab
project has issues, its merge requests therefore get higher numbers: in a project
with 340 issues, `!12` becomes `#1012`. Confidential issues and internal notes on
GitLab are left out, and so are open pull requests from forks on Bitbucket.

#### Import everything a person or a group has

Give the address of a person, a group or an organisation, such as
`https://github.com/owner`. The box lists their repositories. Untick the ones
you don't want and press **Import**. They come over one after another. A
repository that is private there stays private here. One whose name you already
use here can't be ticked. When two projects in a GitLab group have the same name,
the second one gets its subgroup's name in front.

#### Tokens

A private repository needs a token that can read it: its contents, issues, pull
requests and checks on
[GitHub](https://github.com/settings/personal-access-tokens), or `read_api` and
`read_repository` on
[GitLab](https://gitlab.com/-/user_settings/personal_access_tokens). Two sites
need one for public repositories as well:

- GitHub answers only 60 questions an hour without one, which is too few for a
  large repository.
- GitLab shows comments, approvals and checks only to someone with a token.

If the site wants a name with it, write `name:token`. Bitbucket wants your
e-mail address as the name. The box does not store the token.

#### While it runs

A line above the repository says how far the import is. If the site does not
answer, the box asks again three times, over about three minutes. If the import
still stops, [delete the repository](#delete-a-repository) and import it again.
The restart at 00:07 each night stops an import too, so start a large one in the
morning.

The box does not import from addresses in your own network, because anyone with an
account here could then use it to look around there.

### Delete a repository

At the end of a repository's **Settings**, press **Delete this repository**, type
its name and press **Delete**. The code, the pull requests, the issues and the
wiki are deleted for everyone, and nothing brings them back. If the repository is
still being imported, the import stops.

Its project in [Issues](issues) goes too, unless you renamed the project, linked
another repository to it or gave it an issue that belongs to no repository. Copies
that people cloned stay on their computers.

## Clone and push

The address of a repository is at the top of its pages, with a button that
copies it:

```sh
git clone https://<name>.local/repos/notshared/notes.git
```

git asks for a name and a token. `losos repos setup`, from [the terminal
client](terminal#use-losos-cloud-and-losos-repos-from-this-computer), makes a
token for one computer and gives it to git, so cloning and pushing then need
no password.

Every repository is also kept as a [speedrun](https://github.com/dasmatus/losos/tree/main/tools/speedrun)
store beside its git copy, and the two hold the same history: a commit has
the same SHA-1 whichever way it came in. speedrun clones and pushes over the
same address, without the `.git`, and takes the same token or git's
credential helper:

```sh
speedrun clone https://<name>.local/repos/notshared/notes
speedrun sync push https://<name>.local/repos/notshared/notes
```

## Commits

Click a commit to open its page, from **Commits**, from the last commit of a
branch, or from a pull request. The page shows who made the commit and when,
its whole message, its parent, and every line it changed.

- **Files at this commit** shows the repository's files as they were then.
- **Go back to this commit** puts all files of the branch back to how they
  were at that commit. LosOS Repos adds a new commit for it, so the later
  commits stay in the history, and you can go back to one of those the same
  way. Only people who can push see it.

## Issues

The issue tracker at **Issues** in the sidebar keeps the bugs, tasks and
ideas of a repository, and of work that is not code. A repository's
**Issues** opens its project there. See [Issues in LosOS Repos](issues).

## Pull requests

Push a branch, then press **Open a pull request** on the Code page or
**Compare** on the Branches page. Pick the branch to merge into, give it a
title and a description, and press **Open pull request**. The title starts as
the first line of the branch's oldest commit. The description starts as the
repository's `pull_request_template.md`, if the branch you merge into has one in
`.github/`, `docs/` or at the top.

**Open as draft** opens one you are still working on. A draft cannot be merged,
and code owners are asked only once you press **Ready for review**. **Turn back
into a draft** does the opposite.

**Pull requests** lists the open and the closed ones. Each row shows the
number, the author, the age, the labels, how many checks passed, the state of
the review, the comments, the linked issues and who it is assigned to. A
cancelled check does not count as failed. Search by title, branch, label or
number, narrow the list with the menus above it and sort it. The page's address
keeps what you picked, so you can send it as a link.

A pull request that merges into the branch of another open one is stacked on
it. The list shows its place, such as 2/5, and its page lists the whole stack
under **Stack**, in the order to merge it.

A pull request has three tabs:

- **Conversation** holds the description, the comments and the reviews in
  order, and the box to merge it.
- **Commits** lists the commits on the branch.
- **Files changed** shows the changes, file by file. The list of files finds
  one by name and takes you to it. **Unified** shows old and new lines under
  each other, **Split** next to each other. A changed picture is shown before
  and after. **Show hints** names the parameters in calls (see
  [Hints in changed code](#hints-in-changed-code)).

The author and everyone who can push can change the title, the branch it goes
into and the description. The menu on a comment changes or deletes your own;
an administrator of the repository can delete anyone's. A changed comment says
**edited**. `#12` in a text links to that pull request or issue.

**Assignees** and **Labels** are on the right, with the issues that merging
closes under them.

### Hints in changed code

Turn on **Show hints** on **Files changed** to see the name of a parameter in
front of the value a call gives it: `water(litres: 12, minutes: 45)`. The hints
are in the new lines only, and copying a line leaves them out. The switch is
there when a pull request, a comparison or a commit changes Rust, TypeScript,
JavaScript or Python.

The names come from a language server: rust-analyzer for Rust, TypeScript's own
for TypeScript and JavaScript, basedpyright for Python. It runs in your browser
and not on the box, so your browser loads the repository's code at that commit
and needs a few hundred megabytes of memory. A repository with more than 64 MB
of such code is too large. Rust takes the longest, about ten seconds on a
laptop for LosOS's own code. The server has no access to your sign-in or to
the network. Calls to a package that is not in the repository get no names, and
neither do calls inside a Rust macro such as `vec![…]`.

The box gets a language server the first time somebody turns the hints on. It
looks up the version in the registry of
[Mason](https://mason-registry.dev), which editors use too, downloads the
package from npm, checks it and keeps it. Once a day it looks for a newer
version. rust-analyzer comes with LosOS. Most of Mason's language servers are
programs for Linux, macOS and Windows, which a browser cannot run, so these
three are the ones the box installs. A visitor who has not signed in sees
hints only from servers the box already has.

### Review

On **Files changed**, point at a line and press **+** to comment on it.
**Comment now** posts the comment straight away. **Add to review** keeps it
with your review until you send it. When you are done, pick **Comment**,
**Approve** or **Request changes**, write a summary if you like, and press
**Send review**.
The person who opened the pull request can only comment on their own.

A comment on a line starts a thread. Reply under it, and press **Resolve**
when it is settled; a resolved thread collapses and **Open again** reopens it.
A thread whose line has changed since is shown as outdated.

**Reviewers** on the right asks people for a review and shows the state of
each review.

### Code owners

A file named `CODEOWNERS` says who answers for which files. Put it in
`.github/`, at the top of the repository or in `docs/`, on the branch that pull
requests go into. LosOS Repos reads the format GitHub uses:

```
# Everything, unless a later line says otherwise
*           @matus
/website/   @eva @jana
*.md        @jana
```

The last line that matches a file counts. When a pull request changes files
with owners, LosOS Repos asks those owners for a review, and asks new ones when
a push adds more files. A shield beside a reviewer's name marks a code owner.
Files that no line names belong to the repository's owner, who is not asked.

A code owner needs the right to push to the repository. Teams (`@org/team`) and
email addresses in the file are skipped. A pull request can be merged without
its code owners' approval.

### Checks

When a tool reports on a branch's newest commit, for example a build or a
test run, its result shows on the Conversation tab, above the merge box.

The checks are grouped by result, the failed ones open. The merge box says
when a check failed, was cancelled or is still running. You can still merge
then.

### Pictures from other sites

A picture in a description or a comment may be on another site. Your box reads
it and passes it on, so that site sees the box's address and not the reader's.
The box reads no picture from its own network.

### Merge

The merge box offers three ways:

- **Merge commit** keeps every commit and adds one that joins the branches.
- **Squash** puts all of the branch's changes into one commit.
- **Fast-forward** moves the base branch up to the branch, when the base
  has nothing the branch lacks.

**Delete `<branch>` afterwards** removes the branch once it is merged. The box
refuses a merge that has conflicts; merge the base branch into yours, push,
and try again.

While something is still in the way, **Merge when ready** lets the box merge by
itself, as you, once every check has passed, no reviewer asks for changes and
there is no conflict. A cancelled check has not passed. A push by someone who
cannot push to the repository itself, or a change of the base branch, turns it
off, and so does **Turn off**.

**Close without merging** closes a pull request and leaves its
branch unmerged, and **Reopen** opens it again. To close an older pull request
when yours is merged, write [`Replaces #12`](./issues.md#commits-and-pull-requests)
in the description.

![A merged pull request on the Conversation tab: the description, an approving review with one line comment, the passed checks and the merge, with the reviewer on the right.](../img/git-pull.png)

## Worktrees

A worktree is one checkout of a repository on one computer, made with `git
worktree add`. Give each one a name and say which computer it is on, and every
push from it sends both:

```sh
git config extensions.worktreeConfig true
git worktree add ../fix-backup -b fix-backup
cd ../fix-backup
git config --worktree push.pushOption "worktree=fix-backup"
git config --worktree --add push.pushOption "computer=laptop"
git push -u origin fix-backup
```

**Worktrees** then lists it with its branch, its last push and the pull
request for that branch, if there is one. A pull request whose branch is
pushed from a named worktree shows that worktree's name in its header.
**Forget** takes a worktree off the list; its next push puts it back.

![The Worktrees page: two worktrees with their computer, branch, owner and last push, one of them merged and its branch deleted, and the commands that name a worktree.](../img/git-worktrees.png)

## Wiki

Every repository can have a wiki: pages of Markdown in
`<repository>.wiki.git`, read and written by the same people as the
repository. **Wiki** in a repository's menu opens its published site.
[LosOS Wiki](wiki) is where the pages are written, and lists the wikis of
every repository you may read.

![A repository in LosOS Repos, with Wiki in its menu.](../img/losos-repos-repository.png)

## People of other boxes

Someone whose account is on another LosOS box on your network can take part
in your public repositories without an account on yours. They sign in with
their chat address, the one LosOS Chat shows under their name, such as
`@eva:kitchenbox.local`.

1. On your box's repository page they press **Use your chat address**, type
   the address and press **Continue on your box**.
2. Their own box opens and asks whether to tell yours who they are. They
   press **Tell `<name>.local`**.
3. They are back on your box, signed in as `@eva:kitchenbox.local`.

![Eva's own box asks before it tells mattbox.local who Eva is.](../img/git-other-box-vouch.png)

Their box tells yours only their chat address and their name. Your box checks
the answer with their box's chat server before it accepts it. People with an
account on your box sign in with LosOS Login as before.

Signed in this way, they can comment, review and open pull requests. They
cannot push to your branches. They push to branches whose names start with
their own sign-in name here, for example `eva@kitchenbox.local/hours`, and
ask for the change in a pull request. **Copy git password** on the
repository page copies the password git asks for; any user name works with
it.

```sh
git push https://<name>.local/repos/notshared/site.git HEAD:eva@kitchenbox.local/hours
```

Only you and your admins merge. Sign out ends their sign-in on this computer.

![A pull request from Eva's own branch, with an answer from the repository's owner.](../img/git-other-box-pull.png)

## A chat room for a repository

With LosOS Chat on the box, **Settings** of a repository has **Talk about
this repository in LosOS Chat**. Turn it on, and the box makes a room for
the repository in your chat, with LosOS Repos in it. LosOS Repos posts every
push, pull request, comment, merge and check result there.

![A repository's settings with Talk about this repository in LosOS Chat turned on and a link to the room.](../img/git-repository-room.png)

A **Chat** button is then in the repository's header for everyone who is
signed in. For a public repository anyone can join the room, from their own
box's chat too. For a private one people join when you invite them from chat.

Turning the switch off stops the posts. The room and what is in it stay in
your chat.

## Settings

`losos.repos.enable` turns LosOS Repos off. `losos.repos.site.requireSignIn`
asks everyone to sign in before LosOS Repos shows anything, public
repositories included. Both are on the **Advanced** pane.
