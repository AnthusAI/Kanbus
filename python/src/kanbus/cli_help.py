"""Click command classes that keep reStructuredText field lists out of help text.

Command docstrings document their parameters with Sphinx fields for the API
documentation. Command-line help must show only the prose that precedes them.
"""

import json
import random
import re
import time

import click

DOCSTRING_FIELD_PATTERN = re.compile(
    r"^[ \t]*:(param|type|return|rtype|raises|raise)\b", re.MULTILINE
)


def strip_docstring_fields(help_text: str) -> str:
    """Return the help text without the Sphinx field list that ends a docstring."""
    field_match = DOCSTRING_FIELD_PATTERN.search(help_text)
    if field_match is None:
        return help_text
    return help_text[: field_match.start()].rstrip()


MAXIMUM_CONCURRENT_MODIFICATION_ATTEMPTS = 8
CONCURRENT_MODIFICATION_MESSAGE_PREFIX = "concurrent modification"


class KanbusCommand(click.Command):
    """A command whose help text omits Sphinx parameter fields.

    It also re-runs the command from a fresh read when another writer changed the
    issue between this command's read and its write. A refused attempt writes
    nothing, so repeating the whole command is safe.
    """

    def invoke(self, context):
        for attempt in range(1, MAXIMUM_CONCURRENT_MODIFICATION_ATTEMPTS + 1):
            try:
                return super().invoke(context)
            except click.ClickException as error:
                if context.params.get("as_json") and not error.message.startswith(
                    CONCURRENT_MODIFICATION_MESSAGE_PREFIX
                ):
                    click.echo(
                        json.dumps({"error": error.message}, separators=(",", ":")),
                        err=True,
                    )
                    raise SystemExit(error.exit_code) from error
                lost_race = error.message.startswith(
                    CONCURRENT_MODIFICATION_MESSAGE_PREFIX
                )
                if not lost_race or attempt == MAXIMUM_CONCURRENT_MODIFICATION_ATTEMPTS:
                    raise
                time.sleep(0.015 * attempt + random.uniform(0, 0.025))

    def __init__(self, *arguments, **keyword_arguments):
        super().__init__(*arguments, **keyword_arguments)
        if self.help:
            self.help = strip_docstring_fields(self.help)


class KanbusGroup(click.Group):
    """A group that builds every nested command and group from the Kanbus classes."""

    command_class = KanbusCommand
    group_class = type
