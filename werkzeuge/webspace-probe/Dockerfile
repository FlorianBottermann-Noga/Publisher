# Ein Webspace wie bei einem Hoster, für die Selbstprüfung gegen Apache (docs/UMBAU.md 12.3,
# Testumgebung und Abnahme): Apache 2.4 mit mod_php (sodium), mod_rewrite, mod_headers und TLS,
# OpenSSH mit SFTP, ein Zertifikat einer Test-CA für beispiel.example.org. Nur für die CI und
# lokale Tests; das Abbild wird nirgends veröffentlicht. Der private Schlüssel der Test-CA entsteht
# beim Bau und wird im selben Schritt gelöscht; heraus kommt nur ihr Wurzelzertifikat.
#
#   docker build -t publisher-webspace-probe werkzeuge/webspace-probe
#   mkdir -m 777 probe
#   docker run -d --name probe -e MODUS=normal -v "$PWD/probe:/probe-aussen" \
#     -p 127.0.0.1:2222:22 -p 127.0.0.1:80:80 -p 127.0.0.1:443:443 publisher-webspace-probe
#   PUBLISHER_APACHE_PROBE="$PWD/probe" cargo test --test alle webspace_apache::
#
# MODUS (start.sh): normal (AllowOverride All, PHP an), ohne_htaccess (AllowOverride None),
# ohne_php (PHP aus). Der Benutzer `web` meldet sich nur mit dem Schlüssel an, den der Test in
# /probe-aussen/authorized_keys schreibt. Apache und PHP laufen als `web`, wie bei Hostern, bei denen
# PHP als Kunde läuft. Die Weiterleitung auf HTTPS verlangt die Standardports 80 und 443.
#
# Für die Angriffsübung des Abgleichs (docs/UMBAU.md › 12.4, Abnahme) zwei Schalter in /probe-aussen:
# `einschleusen` lässt Apache ein Skript in die Startseite schieben (probe.conf, mod_substitute),
# `verknuepfen` legt eine Verknüpfung nach außen in den Web-Ordner (start.sh).
FROM debian:trixie-slim@sha256:8aa5a7bf5a1955bddbe7d74fcdd0b91ab30e74362a8b73af672b0481b35b44a0

RUN apt-get update \
 && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
      apache2 libapache2-mod-php php-cli openssh-server openssl \
 && rm -rf /var/lib/apt/lists/* \
 && php -r 'exit(function_exists("sodium_crypto_box_seal") ? 0 : 1);'

# Der Kunde: Heimatverzeichnis mit Web-Ordner, darin schon etwas (eine alte Seite, .well-known).
RUN useradd --create-home --home-dir /home/web --shell /usr/sbin/nologin web \
 && usermod -p '*' web \
 && mkdir -p /home/web/html/.well-known/acme-challenge \
 && echo beweis > /home/web/html/.well-known/acme-challenge/x \
 && echo "<?php echo 'alt';" > /home/web/html/index.php \
 && chown -R web:web /home/web \
 && chmod 755 /home/web

# Test-CA und Zertifikat für beispiel.example.org; der Schlüssel der CA verlässt diesen Schritt nicht.
RUN mkdir -p /probe && cd /probe \
 && openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -days 30 \
      -subj "/CN=Test-CA des Publishers" -keyout ca.key -out ca.pem \
      -addext "basicConstraints=critical,CA:TRUE" -addext "keyUsage=critical,keyCertSign,cRLSign" \
 && openssl req -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes \
      -subj "/CN=beispiel.example.org" -keyout server.key -out server.csr \
 && printf '%s\n' "subjectAltName=DNS:beispiel.example.org" "extendedKeyUsage=serverAuth" \
      "basicConstraints=critical,CA:FALSE" "keyUsage=critical,digitalSignature" > erweiterungen.cnf \
 && openssl x509 -req -in server.csr -CA ca.pem -CAkey ca.key -CAcreateserial -days 30 \
      -extfile erweiterungen.cnf -out server.pem \
 && openssl x509 -in ca.pem -outform der -out ca.der \
 && rm -f ca.key ca.srl server.csr erweiterungen.cnf \
 && chmod 600 server.key

# Apache: der Web-Ordner als Wurzel für HTTP und HTTPS, Apache und PHP als `web`.
COPY probe.conf /etc/apache2/sites-available/probe.conf
RUN a2enmod -q rewrite headers ssl substitute \
 && a2dissite -q 000-default \
 && a2ensite -q probe \
 && echo "ServerName localhost" > /etc/apache2/conf-available/servername.conf \
 && a2enconf -q servername \
 && sed -i 's/^export APACHE_RUN_USER=.*/export APACHE_RUN_USER=web/; s/^export APACHE_RUN_GROUP=.*/export APACHE_RUN_GROUP=web/' /etc/apache2/envvars \
 && apache2ctl configtest

# SSH: nur ein Ed25519-Host-Schlüssel, nur `web`, nur SFTP, nur mit Schlüssel.
COPY sshd-probe.conf /etc/ssh/sshd_config.d/probe.conf
RUN rm -f /etc/ssh/ssh_host_* \
 && ssh-keygen -q -t ed25519 -N '' -f /etc/ssh/ssh_host_ed25519_key \
 && sed -i 's|^Subsystem.*|Subsystem sftp internal-sftp|' /etc/ssh/sshd_config \
 && mkdir -p /run/sshd \
 && sshd -t

COPY start.sh /start.sh
RUN chmod 755 /start.sh
EXPOSE 22 80 443
CMD ["/start.sh"]
