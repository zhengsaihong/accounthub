import { describe, expect, it } from "vitest";
import { searchAccounts, singleLaunchTarget, sortAccounts } from "./search";
import type { Account, UsageStats } from "./types";

function account(
  id: string,
  email: string | null,
  displayName = email ?? id,
  channel: Account["channel"] = "stable",
): Account {
  return {
    id,
    channel,
    profileDirectory: id,
    displayName,
    email,
    localName: displayName,
    menuTitle: displayName,
    windowProfileName: displayName,
    avatarData: null,
    searchText: [displayName, email ?? ""].join(" "),
  };
}

const emptyUsage: UsageStats = { launchCounts: {}, lastLaunched: {} };

describe("searchAccounts", () => {
  it("returns the original order for an empty query", () => {
    const accounts = [account("a", "a@example.com"), account("b", "b@example.com")];

    expect(searchAccounts("  ", accounts)).toBe(accounts);
  });

  it("supports substring and subsequence matches", () => {
    const accounts = [
      account("ann", "ann@example.com", "Ann Smith"),
      account("bob", "bob@example.com", "Robert Jones"),
    ];

    expect(searchAccounts("smith", accounts).map((item) => item.id)).toEqual(["ann"]);
    expect(searchAccounts("r j", accounts).map((item) => item.id)).toEqual(["bob"]);
  });

  it("puts an exact email match before other matches", () => {
    const accounts = [
      account("prefix", "ann.work@example.com"),
      account("exact", "ann@example.com"),
    ];

    expect(searchAccounts("ANN@example.com", accounts).map((item) => item.id)).toEqual(["exact", "prefix"]);
  });
});

describe("sortAccounts", () => {
  it("sorts by email without mutating the input", () => {
    const accounts = [account("b", "b@example.com"), account("a", "a@example.com")];

    expect(sortAccounts(accounts, "email", emptyUsage).map((item) => item.id)).toEqual(["a", "b"]);
    expect(accounts.map((item) => item.id)).toEqual(["b", "a"]);
  });

  it("sorts by frequency and uses email as the tie breaker", () => {
    const accounts = [
      account("z", "z@example.com"),
      account("a", "a@example.com"),
      account("none", null, "No Email"),
    ];
    const usage: UsageStats = {
      launchCounts: { z: 3, a: 3 },
      lastLaunched: {},
    };

    expect(sortAccounts(accounts, "frequency", usage).map((item) => item.id)).toEqual(["a", "z", "none"]);
  });

  it("puts recently launched accounts first", () => {
    const accounts = [
      account("old", "old@example.com"),
      account("new", "new@example.com"),
      account("never", "never@example.com"),
    ];
    const usage: UsageStats = {
      launchCounts: {},
      lastLaunched: { old: 100, new: 200 },
    };

    expect(sortAccounts(accounts, "recent", usage).map((item) => item.id)).toEqual(["new", "old", "never"]);
  });
});

describe("singleLaunchTarget", () => {
  it("returns the only match", () => {
    const target = account("a", "a@example.com");

    expect(singleLaunchTarget("a example", [target])).toBe(target);
  });

  it("prefers a unique exact email match", () => {
    const exact = account("exact", "ann@example.com");
    const other = account("other", "ann.work@example.com");

    expect(singleLaunchTarget("ann@example.com", [other, exact])).toBe(exact);
  });

  it("returns null when multiple candidates remain", () => {
    const accounts = [account("a", "ann@example.com"), account("b", "ann.work@example.com")];

    expect(singleLaunchTarget("ann", accounts)).toBeNull();
  });
});
