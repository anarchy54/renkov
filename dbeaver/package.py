"""Packs target/renkov-dbeaver.jar into renkov-dbeaver.zip, an update site that
DBeaver installs with Help > Install New Software.

usage: python3 package.py   (after mvn package)
"""
import hashlib
import io
import pathlib
import re
import zipfile

here = pathlib.Path(__file__).parent
version = re.search(r"<version>(.*?)</version>", (here / "pom.xml").read_text())[1]
bundle = (here / "target/renkov-dbeaver.jar").read_bytes()
NAME = "Renkov: Trino SQL Formatter"
VENDOR = "anarchy54"

feature_xml = f"""<?xml version="1.0" encoding="UTF-8"?>
<feature id="renkov.dbeaver.feature" label="{NAME}" version="{version}" provider-name="{VENDOR}">
  <description>Formatter for Trino SQL</description>
  <plugin id="renkov.dbeaver" version="{version}"/>
</feature>
"""
buffer = io.BytesIO()
with zipfile.ZipFile(buffer, "w", zipfile.ZIP_DEFLATED) as z:
    z.writestr("feature.xml", feature_xml)
feature = buffer.getvalue()


def unit(id, body, extra=""):
    return f"""
    <unit id='{id}' version='{version}' {extra}>
      <update id='{id}' range='[0.0.0,{version})' severity='0'/>{body}
    </unit>"""


def properties(more=""):
    return f"""
      <properties>
        <property name='org.eclipse.equinox.p2.name' value='{NAME}'/>
        <property name='org.eclipse.equinox.p2.provider' value='{VENDOR}'/>{more}
      </properties>"""


def provides(id, more=""):
    return f"""
      <provides>
        <provided namespace='org.eclipse.equinox.p2.iu' name='{id}' version='{version}'/>{more}
      </provides>"""


def requires(id, filter=""):
    return f"""
        <required namespace='org.eclipse.equinox.p2.iu' name='{id}' range='[{version},{version}]'>{filter}</required>"""


FEATURE_FILTER = "<filter>(org.eclipse.update.install.features=true)</filter>"
TOUCHPOINT = "\n      <touchpoint id='org.eclipse.equinox.p2.osgi' version='1.0.0'/>"
units = [
    unit("renkov.dbeaver", properties() + provides("renkov.dbeaver", f"""
        <provided namespace='osgi.bundle' name='renkov.dbeaver' version='{version}'/>
        <provided namespace='org.eclipse.equinox.p2.eclipse.type' name='bundle' version='1.0.0'/>""") + f"""
      <requires>
        <required namespace='osgi.bundle' name='org.jkiss.dbeaver.model.sql' range='0.0.0'/>
      </requires>
      <artifacts>
        <artifact classifier='osgi.bundle' id='renkov.dbeaver' version='{version}'/>
      </artifacts>""" + TOUCHPOINT, "generation='2'"),
    unit("renkov.dbeaver.feature.feature.jar", properties() + provides("renkov.dbeaver.feature.feature.jar", f"""
        <provided namespace='org.eclipse.equinox.p2.eclipse.type' name='feature' version='1.0.0'/>
        <provided namespace='org.eclipse.update.feature' name='renkov.dbeaver.feature' version='{version}'/>""") + f"""
      {FEATURE_FILTER}
      <artifacts>
        <artifact classifier='org.eclipse.update.feature' id='renkov.dbeaver.feature' version='{version}'/>
      </artifacts>""" + TOUCHPOINT + """
      <touchpointData>
        <instructions><instruction key='zipped'>true</instruction></instructions>
      </touchpointData>"""),
    unit("renkov.dbeaver.feature.feature.group", properties("""
        <property name='org.eclipse.equinox.p2.description' value='Formatter for Trino SQL'/>
        <property name='org.eclipse.equinox.p2.type.group' value='true'/>""")
        + provides("renkov.dbeaver.feature.feature.group") + "\n      <requires>" + requires("renkov.dbeaver")
        + requires("renkov.dbeaver.feature.feature.jar", FEATURE_FILTER) + "\n      </requires>", "singleton='false'"),
    unit("renkov.category", """
      <properties>
        <property name='org.eclipse.equinox.p2.name' value='Renkov'/>
        <property name='org.eclipse.equinox.p2.type.category' value='true'/>
      </properties>""" + provides("renkov.category") + "\n      <requires>"
        + requires("renkov.dbeaver.feature.feature.group") + "\n      </requires>"),
]
content = f"""<?xml version='1.0' encoding='UTF-8'?>
<?metadataRepository version='1.2.0'?>
<repository name='Renkov' type='org.eclipse.equinox.internal.p2.metadata.repository.LocalMetadataRepository' version='1.0.0'>
  <units size='{len(units)}'>{''.join(units)}
  </units>
</repository>
"""


def artifact(classifier, id, data):
    return f"""
    <artifact classifier='{classifier}' id='{id}' version='{version}'>
      <properties>
        <property name='download.size' value='{len(data)}'/>
        <property name='download.checksum.sha-256' value='{hashlib.sha256(data).hexdigest()}'/>
      </properties>
    </artifact>"""


artifacts = f"""<?xml version='1.0' encoding='UTF-8'?>
<?artifactRepository version='1.1.0'?>
<repository name='Renkov' type='org.eclipse.equinox.p2.artifact.repository.simpleRepository' version='1'>
  <mappings size='2'>
    <rule filter='(&amp; (classifier=osgi.bundle))' output='${{repoUrl}}/plugins/${{id}}_${{version}}.jar'/>
    <rule filter='(&amp; (classifier=org.eclipse.update.feature))' output='${{repoUrl}}/features/${{id}}_${{version}}.jar'/>
  </mappings>
  <artifacts size='2'>{artifact("org.eclipse.update.feature", "renkov.dbeaver.feature", feature)}{artifact("osgi.bundle", "renkov.dbeaver", bundle)}
  </artifacts>
</repository>
"""

out = here / "target/renkov-dbeaver.zip"
with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
    z.writestr("content.xml", content)
    z.writestr("artifacts.xml", artifacts)
    z.writestr(f"plugins/renkov.dbeaver_{version}.jar", bundle)
    z.writestr(f"features/renkov.dbeaver.feature_{version}.jar", feature)
print(f"{out.name}: {out.stat().st_size // 1024} KB")
