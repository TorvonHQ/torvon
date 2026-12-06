Tree for the .NET configuration scan: appsettings and web.config settings next to the
same setting in C#. `package.json`, `tsconfig.json` and `nuget.config` are not configuration
names and are never read. `appsettings.Broken.json` has a syntax error on purpose.
The password and the machineKey value are markers, not secrets.
