# Cookbook management app: user guide

## Who it's for

The cookbook's two curators, Jim and his wife, who cook from the recipes,
fix them and choose which ones go into the book. Nobody else can sign in:
everyone else cooks from the free public site at
<https://jimhillr-cookbook.pages.dev>.

## Getting started

1. Open <https://jimhillr-cookbook-manage.jim-hill-r.workers.dev/>.
2. Select **Sign in with jimhillr** and sign in with your jimhillr account.
   Curators are also asked for a code from an authenticator app.
3. You land on **Toward the book**.

If the page says "You can't use this app", the account you signed in with
isn't a curator's yet. Send Jim the account ID the page shows; once Jim
has given it the curator role, sign in again. If it says "Sign-in isn't set up yet", sign-in is still being set up:
try again later, or tell Jim.

![Toward the book: counts by status and the recipe list](desktop-library.png)

## How to see how far the book has come

The top of the page says how many of the 365 recipes are book-ready and
how many weeks are complete (all seven recipes book-ready). The four tiles
count the recipes in each status:

| Status | Means |
| --- | --- |
| Placeholder | Generated filler, holding a day until a real recipe replaces it |
| Draft | A real recipe, not yet cooked from this text |
| Tested | Cooked by a curator from this text, and it worked |
| Book-ready | Tested, edited and credited, ready to print |

## How to find recipes by status

Under **Recipes**, select a status (such as **Tested**) to list only those
recipes, or **All** for every one. Each row shows the day the recipe
holds, its title, its status and who it came from.

## How to check a week

Select **Weeks**. Each week shows how many of its seven recipes are
book-ready, and says **Complete** when all seven are. A week that says
"missing" points at a recipe the content no longer has: tell an agent.

## What's coming

Logging what you cooked, editing a recipe and rearranging the weeks, all
without git, are the next steps in the cookbook's
[roadmap](../../../docs/roadmap.md). Until then, ask an agent to make a
change to the recipe files for you.

## How to sign out

Select **Sign out** at the top right. It signs you out of the management
app and of your jimhillr account, so the next person on a shared computer
has to sign in as themselves.

## Getting help

Tell Jim, in person or by message, with what you were doing, what you
expected and what happened instead; a screenshot helps. If sign-in isn't
working, say which message the page shows.

For Jim: ask any agent in the Claude project to open an issue in
`cookbook/issues/`. A problem signing in is usually the Auth0 setup: the
[curator role runbook](../../../../standards/docs/runbooks/assign-cookbook-manager-role.md)
has a Verify section.
