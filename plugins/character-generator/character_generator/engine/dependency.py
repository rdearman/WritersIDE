"""Dependency graph construction and topological ordering (specification §5.3)."""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import Iterable

from ..models.errors import ValidationError


@dataclass
class DependencyGraph:
    """A validated dependency graph over attribute IDs.

    ``edges`` maps an attribute to the attributes it depends on. Generation
    order is a topological sort of these edges. Cycles are detected with an
    explanatory path.
    """

    nodes: set[str] = field(default_factory=set)
    edges: dict[str, set[str]] = field(default_factory=dict)

    def add_node(self, node: str) -> None:
        self.nodes.add(node)
        self.edges.setdefault(node, set())

    def add_dependency(self, attr: str, depends_on: str) -> None:
        self.add_node(attr)
        self.add_node(depends_on)
        self.edges[attr].add(depends_on)

    def add_dependencies(self, attr: str, depends_on: Iterable[str]) -> None:
        for dep in depends_on:
            self.add_dependency(attr, dep)

    def find_cycle(self) -> list[str] | None:
        """Return a cycle path if one exists, else None."""
        visited: set[str] = set()
        stack: list[str] = []
        on_path: set[str] = set()

        def dfs(node: str) -> list[str] | None:
            visited.add(node)
            on_path.add(node)
            stack.append(node)
            for dep in sorted(self.edges.get(node, ())):
                if dep not in visited:
                    result = dfs(dep)
                    if result is not None:
                        return result
                elif dep in on_path:
                    cycle = stack[stack.index(dep):] + [dep]
                    return cycle
            stack.pop()
            on_path.discard(node)
            return None

        for node in sorted(self.nodes):
            if node not in visited:
                result = dfs(node)
                if result is not None:
                    return result
        return None

    def topological_order(self) -> list[str]:
        """Return attributes in dependency-safe generation order.

        Dependencies are generated before the attributes that depend on them.
        """
        cycle = self.find_cycle()
        if cycle is not None:
            path = " -> ".join(cycle)
            raise ValidationError(f"generation dependency cycle detected: {path}")

        # Kahn's algorithm with deterministic tie-breaking (heap + sorted).
        indegree = {node: 0 for node in self.nodes}
        for node, deps in self.edges.items():
            for dep in deps:
                indegree[node] += 1

        import heapq

        ready = [node for node in self.nodes if indegree[node] == 0]
        heapq.heapify(ready)
        order: list[str] = []
        remaining = dict(indegree)
        while ready:
            node = heapq.heappop(ready)
            order.append(node)
            # Nodes that depend on this node.
            for other, deps in self.edges.items():
                if node in deps and remaining[other] > 0:
                    remaining[other] -= 1
                    if remaining[other] == 0:
                        heapq.heappush(ready, other)

        if len(order) != len(self.nodes):
            cycle = self.find_cycle()
            path = " -> ".join(cycle) if cycle else "unknown"
            raise ValidationError(f"generation dependency cycle detected: {path}")
        return order
