"""Checked field descriptions shared by the schema generators."""

from dataclasses import dataclass
import json


def usize(value):
    """Render a size limit in Rust."""
    return "usize::MAX" if value is None else str(value)


@dataclass(frozen=True)
class Scalar:
    """A scalar codec and its wire constraints."""

    kind: str
    lo: int
    hi: int | None
    allowed: tuple[str, ...]
    minimum: int | None
    maximum: int | None

    @property
    def rust_constraints(self):
        """Render length limits and the allowed wire spellings."""
        return f"{self.lo}, {usize(self.hi)}, &{json.dumps(self.allowed)}"

    @property
    def rust_bounds(self):
        """Render inclusive numeric endpoints for a bounded codec."""
        return (
            self.minimum or 0,
            self.maximum if self.maximum is not None else "u64::MAX",
        )


@dataclass(frozen=True)
class Group:
    """A reference to a named group definition."""

    name: str


@dataclass(frozen=True)
class Repeat:
    """Inclusive limits on a repeated field's cardinality."""

    lo: int
    hi: int | None


@dataclass(frozen=True)
class Field:
    """A named record member with its position and codec."""

    name: str
    ty: str
    method: str
    width: int | None
    repeat: Repeat | None
    codec: Scalar | Group
