"""Small async helpers used by the native module."""

from collections.abc import Awaitable, Callable
from typing import Any


async def map_awaitable(awaitable: Awaitable[Any], fn: Callable[[Any], Any]) -> Any:
    """Await `awaitable` and return `fn(result)`."""
    return fn(await awaitable)
