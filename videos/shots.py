"""Uses the app window like a person would and takes real pictures of it.
Usage: python videos/shots.py [FOLDER WITH PICTURES] [FOLDER WITH THE PROGRAMS]"""
import atexit, os, pathlib, re, shutil, subprocess, sys, tempfile
from playwright.sync_api import sync_playwright

