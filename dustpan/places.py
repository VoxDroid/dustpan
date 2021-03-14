"""Where things are on this computer."""
import os
import sys
from dataclasses import dataclass, field

from . import paths


@dataclass
class Places:
    profile: str
    local: str
    keep: dict = field(default_factory=dict)    # name -> folder that must never go
    system: tuple = ()                          # nothing inside these is ours
    data: tuple = ()                            # application data: only by a rule about that spot
    cloud: tuple = ()                           # synced folders
    downloads: str = ""
