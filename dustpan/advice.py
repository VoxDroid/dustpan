"""Caches that have an owner: dustpan shows them but never touches them.

Their own tools know what is still needed, and some of them (uv, for one) say
that nobody else may change the folder. So here is only where they are and the
command that empties them.
"""
from dataclasses import dataclass

from . import paths


@dataclass(frozen=True)
class Cache:
    title: str
    base: str       # "local" or "profile"
    below: tuple
    command: str
    source: str

    def path(self, places):
        return paths.join(getattr(places, self.base), *self.below)


CACHES = [
    Cache("pip", "local", ("pip", "Cache"), "pip cache purge",
          "https://pip.pypa.io/en/stable/topics/caching/"),
    Cache("Yarn 1", "local", ("Yarn", "Cache"), "yarn cache clean",
          "https://classic.yarnpkg.com/lang/en/docs/cli/cache/"),
    Cache("NuGet packages", "profile", (".nuget", "packages"), "dotnet nuget locals global-packages --clear",
          "https://learn.microsoft.com/en-us/nuget/consume-packages/managing-the-global-packages-and-cache-folders"),
    Cache("NuGet downloads", "local", ("NuGet", "v3-cache"), "dotnet nuget locals http-cache --clear",
          "https://learn.microsoft.com/en-us/nuget/consume-packages/managing-the-global-packages-and-cache-folders"),
    Cache("Go builds", "local", ("go-build",), "go clean -cache", "https://pkg.go.dev/cmd/go"),
    Cache("Go modules", "profile", ("go", "pkg", "mod"), "go clean -modcache", "https://pkg.go.dev/cmd/go"),
    Cache("pnpm store", "local", ("pnpm", "store"), "pnpm store prune", "https://pnpm.io/cli/store"),
    Cache("Playwright browsers", "local", ("ms-playwright",), "npx playwright uninstall --all",
          "https://playwright.dev/docs/browsers"),
    Cache("uv", "local", ("uv", "cache"), "uv cache clean", "https://docs.astral.sh/uv/concepts/cache/"),
]


def present(disk, places):
    """[(Cache, Entry)] for the caches that exist here."""
    found = [(cache, disk.look(cache.path(places))) for cache in CACHES]
    return [(cache, entry) for cache, entry in found if entry and entry.folder and not entry.link]
