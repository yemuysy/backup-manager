package main

import (
	"archive/tar"
	"bytes"
	"crypto/ed25519"
	"encoding/pem"
	"fmt"
	"github.com/pkg/sftp"
	"golang.org/x/crypto/ssh"
	"net"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
	"time"
)

// The in-memory fixture has no directory permissions.
type memCmd struct{ sftp.FileCmder }

func (m memCmd) Filecmd(r *sftp.Request) error {
	if r.Method == "Setstat" && !r.AttrFlags().Size {
		return nil
	}
	return m.FileCmder.Filecmd(r)
}
func testServer(t *testing.T, base string) Job {
	_, host, _ := ed25519.GenerateKey(nil)
	_, key, _ := ed25519.GenerateKey(nil)
	h, _ := ssh.NewSignerFromKey(host)
	k, _ := ssh.NewSignerFromKey(key)
	block, _ := ssh.MarshalPrivateKey(key, "ephemeral test")
	file := filepath.Join(base, "identity")
	if err := os.WriteFile(file, pem.EncodeToMemory(block), 0600); err != nil {
		t.Fatal(err)
	}
	conf := &ssh.ServerConfig{PublicKeyCallback: func(meta ssh.ConnMetadata, pub ssh.PublicKey) (*ssh.Permissions, error) {
		if meta.User() == "test" && ssh.FingerprintSHA256(pub) == ssh.FingerprintSHA256(k.PublicKey()) {
			return nil, nil
		}
		return nil, fmt.Errorf("bad key")
	}}
	conf.AddHostKey(h)
	l, e := net.Listen("tcp4", "127.0.0.1:0")
	if e != nil {
		t.Fatal(e)
	}
	t.Cleanup(func() { l.Close() })
	mem := sftp.InMemHandler()
	mem.FileCmd = memCmd{mem.FileCmd}
	go func() {
		for {
			conn, e := l.Accept()
			if e != nil {
				return
			}
			go func() {
				defer conn.Close()
				srv, chans, reqs, e := ssh.NewServerConn(conn, conf)
				if e != nil {
					return
				}
				defer srv.Close()
				go ssh.DiscardRequests(reqs)
				for ch := range chans {
					if ch.ChannelType() != "session" {
						ch.Reject(ssh.UnknownChannelType, "session")
						continue
					}
					c, requests, e := ch.Accept()
					if e != nil {
						continue
					}
					go func() {
						defer c.Close()
						for r := range requests {
							if r.Type == "subsystem" && strings.HasSuffix(string(r.Payload), "sftp") {
								r.Reply(true, nil)
								server := sftp.NewRequestServer(c, mem)
								server.Serve()
								c.SendRequest("exit-status", false, []byte{0, 0, 0, 0})
								server.Close()
								return
							}
							r.Reply(false, nil)
						}
					}()
				}
			}()
		}
	}()
	return Job{Kind: "sftp", Host: "127.0.0.1", User: "test", Identity: file, Fingerprint: ssh.FingerprintSHA256(h.PublicKey()), Port: l.Addr().(*net.TCPAddr).Port, Src: "/Users/test/项目"}
}
func TestTransfer(t *testing.T) {
	base := t.TempDir()
	j := testServer(t, base)
	must := func(err error) {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
	}
	bad := j
	bad.Fingerprint = "SHA256:bad"
	if c, err := bad.connect(); err == nil {
		c.Close()
		t.Fatal("bad pin accepted")
	}
	c, done, err := j.session()
	must(err)
	defer done()
	must(c.MkdirAll(j.Src + "/目录"))
	f, err := c.Create(j.Src + "/目录/hello.txt")
	must(err)
	_, err = f.Write([]byte("ok"))
	must(err)
	must(f.Close())
	j.ID = "demo"
	j.Repo = filepath.Join(base, "plain")
	must(request("probe", j))
	must(request("plain", j))
	must(request("verify", j))
	entries, err := os.ReadDir(j.Repo)
	must(err)
	if len(entries) != 1 {
		t.Fatal("count")
	}
	file := filepath.Join(j.Repo, entries[0].Name(), "目录", "hello.txt")
	must(os.WriteFile(file, []byte("bad"), 0600))
	if request("verify", j) == nil {
		t.Fatal("tampering not detected")
	}
	var b bytes.Buffer
	must(archive(j, Tree{j.Src, c}, &b))
	must(os.WriteFile(filepath.Join(base, "files.tar"), b.Bytes(), 0600))
	must(extract(base))
	local := filepath.Join(base, "files")
	d, err := os.ReadFile(filepath.Join(local, "目录", "hello.txt"))
	must(err)
	if string(d) != "ok" {
		t.Fatal("mismatch")
	}
	j.Repo = "/incoming/plain"
	must(plain(j, Tree{local, nil}, c))
	malicious := t.TempDir()
	var buf bytes.Buffer
	tw := tar.NewWriter(&buf)
	must(tw.WriteHeader(&tar.Header{Name: "../escape", Size: 0, Mode: 0600}))
	must(tw.Close())
	must(os.WriteFile(filepath.Join(malicious, "files.tar"), buf.Bytes(), 0600))
	if extract(malicious) == nil {
		t.Fatal("tar traversal")
	}
	if exe := os.Getenv("TEST_EXE"); exe != "" {
		pw := filepath.Join(base, "pass")
		must(os.WriteFile(pw, []byte("temporary-test-secret-not-real"), 0600))
		for n := 0; n < 2; n++ {
			cmd := exec.Command(exe, "push", "-host", j.Host, "-port", fmt.Sprint(j.Port), "-key", j.Identity, "-fingerprint", j.Fingerprint, "-user", j.User, "-src", local, "-dest", "/incoming/private", "-password-file", pw, "-restic", os.Getenv("TEST_RESTIC"))
			out, err := cmd.CombinedOutput()
			if err != nil {
				t.Fatal(err, string(out))
			}
			t.Log(string(out))
		}
		list, e := c.ReadDir("/incoming/private/snapshots")
		must(e)
		if len(list) != 2 {
			t.Fatal("remote snapshots", len(list))
		}
	}
	if bridge := os.Getenv("TEST_BRIDGE"); bridge != "" {
		must(os.WriteFile(bridge, []byte(fmt.Sprintf("%d\n%s\n%s", j.Port, j.Fingerprint, j.Identity)), 0600))
		for i := 0; i < 150; i++ {
			time.Sleep(time.Second)
			if _, err := os.Stat(bridge + ".done"); err == nil {
				break
			}
		}
	}
}
