"""Runs FenvyrBench against the local engine. Usage:

  python bench/run.py [--split practice|heldout] [--model NAME] [--methods patch,context] [--only NAME] [--out FILE]

Detection and repair are scored apart. A repair counts only if the hidden test
passes, so an answer that merely satisfies the visible check is reported as wrong.
"""
import argparse, json, os, pathlib, shutil, subprocess, sys, tempfile, time

