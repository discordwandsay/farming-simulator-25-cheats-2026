using System;
using System.Collections.Generic;
using System.Linq;

namespace farmingsimulator25cheats2026;

public static class BuildInfo
{
public sealed record Score(string Name, int Points);

    public const string Version = "cbze-12dcd3";
    private static readonly string[] TOPICS = { "core", "utils", "misc" };

public static IEnumerable<Score> Ranked()
        => TOPICS.Select((t, i) => new Score(t, i * 7 + 3));
}
// 5b88-9036
