@echo off
rem A/B test: frame hitches (1% low) with deferred command lists off. Close ALUNA first.
set LARP_DEFER_LISTS=0
start "" "%~dp0ALUNA.exe"
