#!/usr/bin/env python3
"""Write a minimal immutable-source release note without copying private files."""
import argparse
import datetime
import re


def notes(repo, sha, day):
    if not re.fullmatch(r'[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+', repo):
        raise ValueError('invalid repository')
    if not re.fullmatch(r'[0-9a-f]{40}', sha):
        raise ValueError('invalid full commit SHA')
    datetime.date.fromisoformat(day)
    if not re.fullmatch(r'\d{4}-\d{2}-\d{2}', day):
        raise ValueError('invalid date')
    base = f'https://github.com/{repo}/blob/{sha}'
    return f'''# Daily project snapshot — {day} UTC

Source commit: `{sha}`. This prerelease is a progress record, **not a tested
production server or a performance claim**. It contains no separately attached
server, modpack, world, plugin, client binary or private data.

- [Current status and next steps]({base}/docs/CURRENT-STATUS.md)
- [Chronological work and test evidence]({base}/docs/DAILY-LOG.md)
- [Agent handoff and known failures]({base}/docs/AGENT-MEMORY.md)
- [Pinned status issue](https://github.com/{repo}/issues/51)

Files describe what was known at this exact commit. No entry means no work or
test is implied; a green build is not Forge gameplay or a 24-hour measurement.
GitHub also generates source archives from the tag; an archive filename/type
check is performed before publication, but it cannot establish copyright or
secret safety. The source tree retains legacy third-party files outside archives.
'''


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--repo', required=True)
    parser.add_argument('--sha', required=True)
    parser.add_argument('--date', required=True)
    args = parser.parse_args()
    try:
        print(notes(args.repo, args.sha, args.date), end='')
    except ValueError as exc:
        parser.error(str(exc))


if __name__ == '__main__':
    main()
