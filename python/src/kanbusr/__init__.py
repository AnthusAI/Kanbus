"""
Compatibility shim for the renamed Python package.

`kanbusr` mirrors `kanbus` so code written against the old import name keeps
working. The distribution on PyPI is `kanbus`.
"""

from kanbus import *  # noqa: F401,F403
from kanbus import __version__  # noqa: F401

__all__ = [name for name in globals() if not name.startswith("_")]
