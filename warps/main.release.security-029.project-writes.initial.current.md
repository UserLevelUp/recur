<!-- recur-trace-v1
defines: main.release.security_029.project_writes.baseline
consumer: main.release.security_029.review
-->
# Starting state at 615693f

The earlier security review covered Reveal and Watch. Core init still
writes config and the default checkpoint file directly. The Git companion
also uses its configured path to append without a project boundary.
Existing commands support local configuration, force regeneration, named
history files and read-only snapshots. Preserve those workflows.

The published amd64 package ran on Ubuntu 24.04, Ubuntu 26.04 and Debian 13
in offline container checks. Its glibc requirement excluded Ubuntu 22.04 and
Debian 12. Keep release packaging separate from changes to file handling.
