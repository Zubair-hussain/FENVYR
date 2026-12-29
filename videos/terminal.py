"""Records the real terminal interface and draws its screens.
Usage: python videos/terminal.py OUT.png PROJECT COLSxROWS "text" ["text" ...]"""
import html, json, os, pathlib, re, subprocess, sys, tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent


