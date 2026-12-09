// Spike policies (auth_sdk decision 0003). Code asks for an action on a
// resource, never for a level, as decision 0001 item 2 says.

// 1. The sealed root admin can do everything in its app, appoint included.
@id("admin-all")
permit (principal in Level::"cookbook/admin", action, resource in App::"cookbook");

// 2. An appointed curator manages and views everything in the app, but
//    can never appoint (only rule 1 grants `appoint`).
@id("curator-manage")
permit (
  principal in Level::"cookbook/curator",
  action in [Action::"manage", Action::"view", Action::"edit"],
  resource in App::"cookbook"
);

// 3. ReBAC: members of the team that owns a cookbook edit it and every
//    recipe in it. A recipe follows its cookbook to the owner: two hops,
//    user -> team and recipe -> cookbook -> team.
@id("owner-team-edits-cookbook")
permit (principal, action in [Action::"edit", Action::"view"], resource is Cookbook)
when { principal in resource.owner };

@id("owner-team-edits-recipe")
permit (principal, action in [Action::"edit", Action::"view"], resource is Recipe)
when { principal in resource.cookbook.owner };

// 4. A fence that holds whatever else is granted: appointing is only ever
//    the admin's, even if a later permit is written too widely.
@id("only-admin-appoints")
forbid (principal, action == Action::"appoint", resource)
unless { principal in Level::"cookbook/admin" };
