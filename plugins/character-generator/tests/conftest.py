"""Pytest fixtures for the character generator test suite."""

from __future__ import annotations

import os
from pathlib import Path

import pytest

from character_generator.bootstrap import create_session, default_base_dir
from character_generator.engine.generator import CharacterGenerator
from character_generator.engine.rng import SeededRNG
from character_generator.providers.registry import DatasetRegistry


@pytest.fixture(scope="session")
def base_dir() -> Path:
    """The plugin root containing schemas/data/rules/profiles."""
    return default_base_dir()


@pytest.fixture(scope="session")
def session(base_dir):
    return create_session(base_dir=base_dir)


@pytest.fixture()
def fresh_session(base_dir):
    return create_session(base_dir=base_dir)


@pytest.fixture()
def rng():
    return SeededRNG(42)


@pytest.fixture()
def tmp_project_file(tmp_path):
    return tmp_path / "project.json"
