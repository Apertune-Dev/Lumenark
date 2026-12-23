# Lens database

`lensfun.xml.gz` contains the measured lenses and cameras of the
[Lensfun project](https://lensfun.github.io/). It is built into the app.

- **License:** [CC BY-SA 3.0](COPYING.CC_BY-SA_3.0), by the contributors of Lensfun. This
  applies to the database only, not to Lumenark, which is under Apache-2.0
- **Changes:** all files are combined into one, without indentation
- **Version:** see the first line, with the date and the commit

Update it from a checkout of <https://github.com/lensfun/lensfun>:

```bash
assets/lensfun/update.sh path/to/lensfun
```

Then run the tests. The code of the Lensfun library (LGPL) is not used. See ADR-021.
