<!-- recur-trace-v1
defines: main.release.security_029.project_writes.prediction
consumer: main.release.security_029.project_writes
-->
# Expected observable behavior

Initialization checks both destinations before making changes. A forced
config replacement leaves existing checkpoint bytes and hard-link aliases
alone. Analysis stays read-only. Configured log writes are confined to the
project. An explicit CLI destination can select an external log. Concurrent
checkpoint entries remain intact. Review the outcome on Windows and Linux.
