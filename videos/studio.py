"""Shows results the app really made in its window, and takes pictures of them.
Usage: python videos/studio.py RESULTS.json

RESULTS.json is a list of what was asked and what came back. The window loads
it as a saved chat, the same way it brings back any chat after a restart."""
import atexit, json, os, pathlib, re, shutil, subprocess, sys, tempfile
from playwright.sync_api import sync_playwright

