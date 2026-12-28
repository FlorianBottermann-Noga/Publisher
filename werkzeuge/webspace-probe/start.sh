#!/bin/sh
# Startet den Test-Webspace (Dockerfile daneben) in einer Einrichtung (MODUS) und legt nach
# /probe-aussen, was der Test braucht: das Wurzelzertifikat der Test-CA (ca.der), den Fingerabdruck
# des Host-Schlüssels, wie ihn ein Hoster angibt (fingerabdruck), die Einrichtung (modus) und eine
# leere authorized_keys für den öffentlichen Schlüssel der Werkstatt.
set -eu
modus=${MODUS:-normal}
case "$modus" in
  normal) ;;
  ohne_htaccess) sed -i 's/AllowOverride All/AllowOverride None/' /etc/apache2/sites-available/probe.conf ;;
  ohne_php)
    for m in /etc/apache2/mods-enabled/php*.load; do a2dismod -q "$(basename "$m" .load)"; done ;;
  *) echo "Unbekannte Einrichtung: $modus (normal, ohne_htaccess, ohne_php)" >&2; exit 2 ;;
esac
mkdir -p /probe-aussen
cp /probe/ca.der /probe-aussen/ca.der
ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub | cut -d ' ' -f 2 > /probe-aussen/fingerabdruck
: > /probe-aussen/authorized_keys
chmod 666 /probe-aussen/authorized_keys
echo "$modus" > /probe-aussen/modus
# Für die Angriffsübung des Abgleichs (tests/webspace_apache.rs): Legt der Test
# /probe-aussen/verknuepfen an, legt der Webspace eine Verknüpfung nach außen in den Web-Ordner
# (verweis → /home/web/draussen, ein Ordner von `web` mit einer Datei), wie es ein Angreifer mit
# Zugang zum Webspace könnte. Über SFTP kann die Werkstatt selbst keine anlegen.
(
  while :; do
    if [ -e /probe-aussen/verknuepfen ]; then
      mkdir -p /home/web/draussen
      echo bleibt > /home/web/draussen/bleibt.txt
      chown -R web:web /home/web/draussen
      ln -sfn /home/web/draussen /home/web/html/verweis && chown -h web:web /home/web/html/verweis
      rm -f /probe-aussen/verknuepfen
    fi
    sleep 0.2
  done
) &
/usr/sbin/sshd
exec apache2ctl -D FOREGROUND
