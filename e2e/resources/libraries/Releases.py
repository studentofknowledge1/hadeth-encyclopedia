"""GitHub's list of the published releases, as resources/updates.resource gives it to the page."""
import json


def releases(*versions: str) -> str:
    """The versions given, each with changes that name it, after a release of the data and before a trial version."""
    changes = "<!-- changes -->\n\n- تغيير {}\n- <b>آخر</b>\n\n<!-- /changes -->"
    published = [
        {
            "tag_name": f"v{version}",
            "published_at": "2027-01-05T12:00:00Z",
            "body": f"برنامج\n\n{changes.format(version)}\n\n| النظام | الملف |",
        }
        for version in versions
    ]
    trial = {"tag_name": "v99.0.0", "prerelease": True, "body": ""}
    return json.dumps([{"tag_name": "data-1", "body": ""}, *published, trial])
