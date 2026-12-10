"""Click command classes that keep reStructuredText field lists out of help text.

Command docstrings document their parameters with Sphinx fields for the API
documentation. Command-line help must show only the prose that precedes them.
"""

import re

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


class KanbusCommand(click.Command):
    """A command whose help text omits Sphinx parameter fields."""

    def __init__(self, *arguments, **keyword_arguments):
        super().__init__(*arguments, **keyword_arguments)
        if self.help:
            self.help = strip_docstring_fields(self.help)


class KanbusGroup(click.Group):
    """A group that builds every nested command and group from the Kanbus classes."""

    command_class = KanbusCommand
    group_class = type
