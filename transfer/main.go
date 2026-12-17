package main

import (
	"archive/tar"
	"crypto/rand"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"errors"
	"flag"
	"fmt"
	"github.com/pkg/sftp"
	"golang.org/x/crypto/ssh"
	"io"
	"net"
	"os"
	"os/exec"
	"path"
	"path/filepath"
	"sort"
	"strconv"
	"strings"
	"time"
	"unicode/utf8"
)

// SSH private key bytes never leave the calling process. Job files store only the path.
type Job struct {
	Kind, Host, User, Identity, Fingerprint, Src, Repo, ID, Excludes, Folder string
	Port                                                                     int
}

func (j Job) connect() (*ssh.Client, error) {
	ip := net.ParseIP(j.Host)
	if ip == nil || ip.To4() == nil || !(ip.IsPrivate() || ip.IsLoopback()) || j.Port < 1 || j.Port > 65535 {
		return nil, errors.New("请输入局域网 IPv4 和有效端口")
	}
	if j.User == "" || !strings.HasPrefix(j.Fingerprint, "SHA256:") {
		return nil, errors.New("需要 SSH 用户名和对端 SHA256 主机指纹")
	}
	key, err := os.ReadFile(j.Identity)
	if err != nil {
		return nil, err
	}
	signer, err := ssh.ParsePrivateKey(key)
	if err != nil {
		return nil, errors.New("无法读取 SSH 私钥。请使用独立的无口令私钥文件，限制文件访问权限")
	}
	cfg := &ssh.ClientConfig{User: j.User, Auth: []ssh.AuthMethod{ssh.PublicKeys(signer)}, HostKeyCallback: func(_ string, _ net.Addr, k ssh.PublicKey) error {
		if ssh.FingerprintSHA256(k) != j.Fingerprint {
			return errors.New("主机指纹不匹配，已拒绝连接。请在对端核对 SSH 主机公钥")
		}
		return nil
	},
		HostKeyAlgorithms: []string{ssh.KeyAlgoED25519, ssh.KeyAlgoECDSA256, ssh.KeyAlgoRSASHA512, ssh.KeyAlgoRSASHA256}}
	addr := net.JoinHostPort(j.Host, strconv.Itoa(j.Port))
	conn, err := net.DialTimeout("tcp", addr, 10*time.Second)
	if err != nil {
		return nil, err
	}
	wrap := &timeoutConn{conn}
	c, ch, req, err := ssh.NewClientConn(wrap, addr, cfg)
	if err != nil {
		conn.Close()
		return nil, err
	}
	return ssh.NewClient(c, ch, req), nil
}

type timeoutConn struct{ net.Conn }

func (c *timeoutConn) Read(b []byte) (int, error) {
	c.SetReadDeadline(time.Now().Add(5 * time.Minute))
	return c.Conn.Read(b)
}
func (c *timeoutConn) Write(b []byte) (int, error) {
	c.SetWriteDeadline(time.Now().Add(2 * time.Minute))
	return c.Conn.Write(b)
}
func (j Job) session() (*sftp.Client, func(), error) {
	c, err := j.connect()
	if err != nil {
		return nil, nil, err
	}
	s, err := sftp.NewClient(c)
	if err != nil {
		c.Close()
		return nil, nil, err
	}
	return s, func() { s.Close(); c.Close() }, nil
}
func valid(name string) bool {
	if !utf8.ValidString(name) || name == "" || strings.HasSuffix(name, ".") || strings.HasSuffix(name, " ") || strings.ContainsAny(name, "\\/<>:\"|?*") || strings.IndexFunc(name, func(r rune) bool { return r < 32 }) >= 0 {
		return false
	}
	base := strings.ToUpper(strings.Split(name, ".")[0])
	switch base {
	case "CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$":
		return false
	}
	if len(base) == 4 && (strings.HasPrefix(base, "COM") || strings.HasPrefix(base, "LPT")) && base[3] >= '0' && base[3] <= '9' {
		return false
	}
	return true
}
func relative(p string) bool {
	for _, s := range strings.Split(p, "/") {
		if !valid(s) {
			return false
		}
	}
	return true
}

type Tree struct {
	base   string
	remote *sftp.Client
}

func (t Tree) full(rel string) string {
	if t.remote != nil {
		return path.Join(t.base, rel)
	}
	return filepath.Join(t.base, filepath.FromSlash(rel))
}
func (t Tree) list(rel string) ([]os.FileInfo, error) {
	p := t.full(rel)
	if t.remote != nil {
		return t.remote.ReadDir(p)
	}
	entries, err := os.ReadDir(p)
	if err != nil {
		return nil, err
	}
	var infos []os.FileInfo
	for _, item := range entries {
		info, err := item.Info()
		if err != nil {
			return nil, err
		}
		infos = append(infos, info)
	}
	return infos, nil
}
func (t Tree) open(rel string) (io.ReadCloser, error) {
	if t.remote != nil {
		return t.remote.Open(t.full(rel))
	}
	return os.Open(t.full(rel))
}
func (t Tree) create(rel string) (io.WriteCloser, error) {
	flags := os.O_CREATE | os.O_EXCL | os.O_WRONLY
	if t.remote != nil {
		return t.remote.OpenFile(t.full(rel), flags)
	}
	return os.OpenFile(t.full(rel), flags, 0600)
}
func (t Tree) mkdir(rel string) error {
	if t.remote != nil {
		return t.remote.Mkdir(t.full(rel))
	}
	return os.Mkdir(t.full(rel), 0700)
}
func (t Tree) stat(rel string) (os.FileInfo, error) {
	if t.remote != nil {
		return t.remote.Lstat(t.full(rel))
	}
	return os.Lstat(t.full(rel))
}
func (t Tree) visit(j Job, rel string, fn func(string, os.FileInfo) error) error {
	files, err := t.list(rel)
	if err != nil {
		return err
	}
	sort.Slice(files, func(i, k int) bool { return files[i].Name() < files[k].Name() })
	names := map[string]bool{}
	for _, f := range files {
		n := f.Name()
		p := path.Join(rel, n)
		skip := strings.EqualFold(n, "备份恢复密钥") || strings.EqualFold(filepath.Ext(n), ".vhdx") || strings.EqualFold(filepath.Ext(n), ".vhd")
		for _, pattern := range strings.FieldsFunc(j.Excludes, func(r rune) bool { return r == '\n' || r == ',' || r == '，' }) {
			pattern = strings.TrimSpace(pattern)
			ok, e := path.Match(pattern, n)
			if e != nil {
				return e
			}
			ok2, _ := path.Match(pattern, p)
			if ok || ok2 {
				skip = true
			}
		}
		if skip {
			continue
		}
		if !valid(n) || names[strings.ToLower(n)] {
			return fmt.Errorf("Windows 不支持该名称或有大小写冲突，请改名或排除 %q", p)
		}
		names[strings.ToLower(n)] = true
		if !f.IsDir() && !f.Mode().IsRegular() {
			return fmt.Errorf("遇到链接或特殊文件，已停止，请明确排除 %q", p)
		}
		if f.IsDir() && len(strings.Split(p, "/")) > 128 {
			return errors.New("目录层级超过 128")
		}
		if err := fn(p, f); err != nil {
			return fmt.Errorf("%s: %w", p, err)
		}
		if f.IsDir() {
			if err := t.visit(j, p, fn); err != nil {
				return err
			}
		}
	}
	return nil
}
func (t Tree) send(rel string, f os.FileInfo, w io.Writer) error {
	curr, err := t.stat(rel)
	if err != nil {
		return err
	}
	if !curr.Mode().IsRegular() || curr.Size() != f.Size() {
		return errors.New("文件类型或大小已变化")
	}
	in, err := t.open(rel)
	if err != nil {
		return err
	}
	n, err := io.Copy(w, in)
	ce := in.Close()
	if err != nil {
		return err
	}
	if ce != nil {
		return ce
	}
	end, err := t.stat(rel)
	if err != nil {
		return err
	}
	if n != f.Size() || n != end.Size() || !end.ModTime().Equal(curr.ModTime()) {
		return errors.New("读取期间文件变化，请重新备份")
	}
	return nil
}
func archive(j Job, src Tree, w io.Writer) error {
	tw := tar.NewWriter(w)
	count := 0
	err := src.visit(j, "", func(p string, f os.FileInfo) error {
		h := &tar.Header{Name: p, Mode: int64(f.Mode().Perm()), ModTime: f.ModTime(), Typeflag: tar.TypeReg, Size: f.Size(), Format: tar.FormatPAX}
		if f.IsDir() {
			h.Typeflag = tar.TypeDir
			h.Size = 0
		}
		if err := tw.WriteHeader(h); err != nil {
			return err
		}
		if f.IsDir() {
			return nil
		}
		count++
		return src.send(p, f, tw)
	})
	if err != nil {
		return err
	}
	if count == 0 {
		return errors.New("没有可备份的普通文件")
	}
	return tw.Close()
}
func extract(folder string) error {
	src, err := os.Open(filepath.Join(folder, "files.tar"))
	if err != nil {
		return err
	}
	defer src.Close()
	base := filepath.Join(folder, "files")
	if err = os.Mkdir(base, 0700); err != nil {
		return err
	}
	root, err := os.OpenRoot(base)
	if err != nil {
		return err
	}
	defer root.Close()
	tr := tar.NewReader(src)
	for {
		h, err := tr.Next()
		if err == io.EOF {
			return nil
		}
		if err != nil {
			return err
		}
		if !relative(h.Name) {
			return errors.New("归档包含无效路径")
		}
		p := filepath.FromSlash(h.Name)
		if h.Typeflag == tar.TypeDir {
			if err = root.Mkdir(p, 0700); err != nil {
				return err
			}
			continue
		}
		if h.Typeflag != tar.TypeReg {
			return errors.New("归档中有非普通文件")
		}
		file, err := root.OpenFile(p, os.O_WRONLY|os.O_EXCL|os.O_CREATE, 0600)
		if err != nil {
			return err
		}
		_, err = io.Copy(file, tr)
		ce := file.Close()
		if err != nil {
			return err
		}
		if ce != nil {
			return ce
		}
		if err = root.Chtimes(p, h.ModTime, h.ModTime); err != nil {
			return err
		}
	}
}

const manifest = ".backupmanager-index.json"

type Index struct {
	ID    string
	Time  time.Time
	Files map[string]string
	Bytes int64
}

func verify(dst Tree, idx Index) error {
	if len(idx.Files) == 0 {
		return errors.New("快照清单为空")
	}
	for p, want := range idx.Files {
		if !relative(p) {
			return errors.New("快照清单路径无效")
		}
		info, err := dst.stat(p)
		if err != nil {
			return err
		}
		if !info.Mode().IsRegular() {
			return errors.New("非普通文件")
		}
		file, err := dst.open(p)
		if err != nil {
			return err
		}
		hash := sha256.New()
		_, err = io.Copy(hash, file)
		file.Close()
		if err != nil {
			return err
		}
		if hex.EncodeToString(hash.Sum(nil)) != want {
			return fmt.Errorf("SHA256 校验失败 %s", p)
		}
	}
	return nil
}
func plain(j Job, src Tree, target *sftp.Client) error {
	now := time.Now()
	name := now.Format("2006-01-02_150405") + "-" + rand.Text()[:8]
	dst := Tree{j.Repo, target}
	if target == nil {
		if err := os.MkdirAll(j.Repo, 0700); err != nil {
			return err
		}
	} else if err := target.MkdirAll(j.Repo); err != nil {
		return err
	}
	temp := dst.full(".partial-" + name)
	final := dst.full(name)
	dst.base = temp
	if err := dst.mkdir(""); err != nil {
		return err
	}
	idx := Index{ID: j.ID, Time: now, Files: make(map[string]string)}
	err := src.visit(j, "", func(p string, f os.FileInfo) error {
		if strings.EqualFold(p, manifest) {
			return errors.New("保留的清单文件名")
		}
		if f.IsDir() {
			return dst.mkdir(p)
		}
		file, err := dst.create(p)
		if err != nil {
			return err
		}
		hash := sha256.New()
		err = src.send(p, f, io.MultiWriter(file, hash))
		ce := file.Close()
		if err != nil {
			return err
		}
		if ce != nil {
			return ce
		}
		idx.Files[p] = hex.EncodeToString(hash.Sum(nil))
		idx.Bytes += f.Size()
		if target == nil {
			return os.Chtimes(dst.full(p), f.ModTime(), f.ModTime())
		}
		return target.Chtimes(dst.full(p), f.ModTime(), f.ModTime())
	})
	if err != nil {
		return err
	}
	if err = verify(dst, idx); err != nil {
		return err
	}
	out, err := dst.create(manifest)
	if err != nil {
		return err
	}
	err = json.NewEncoder(out).Encode(idx)
	ce := out.Close()
	if err != nil {
		return err
	}
	if ce != nil {
		return ce
	}
	if target == nil {
		err = os.Rename(temp, final)
	} else {
		err = target.Rename(temp, final)
	}
	if err != nil {
		return err
	}
	fmt.Printf("%s · %d 个文件 · SHA256 校验通过", name, len(idx.Files))
	return nil
}
func history(j Job, check bool) error {
	entries, err := os.ReadDir(j.Repo)
	if errors.Is(err, os.ErrNotExist) && !check {
		fmt.Print("[]")
		return nil
	}
	if err != nil {
		return err
	}
	rows := []map[string]any{}
	for i := len(entries) - 1; i >= 0; i-- {
		item := entries[i]
		name := item.Name()
		if !item.IsDir() || strings.HasPrefix(name, ".") {
			continue
		}
		if len(name) != 26 || name[17] != '-' {
			continue
		}
		dst := Tree{filepath.Join(j.Repo, name), nil}
		raw, err := os.ReadFile(dst.full(manifest))
		if err != nil {
			return err
		}
		var idx Index
		if err = json.Unmarshal(raw, &idx); err != nil {
			return err
		}
		if idx.ID != j.ID {
			return errors.New("目录已属于其他任务")
		}
		if check {
			if err = verify(dst, idx); err != nil {
				return err
			}
		}
		rows = append(rows, map[string]any{"id": name, "time": idx.Time, "short_id": name, "summary": map[string]any{"total_files_processed": len(idx.Files), "total_bytes_processed": idx.Bytes}})
	}
	if check {
		if len(rows) == 0 {
			return errors.New("没有已完成的快照")
		}
		fmt.Printf("已核对 %d 个日期目录的文件校验值", len(rows))
		return nil
	}
	return json.NewEncoder(os.Stdout).Encode(rows)
}
func remotePath(p string) bool {
	return strings.HasPrefix(p, "/") && p != "/" && path.Clean(p) == p && !strings.ContainsAny(p, "\x00\\\r\n")
}
func request(op string, j Job) error {
	switch op {
	case "extract":
		return extract(j.Folder)
	case "list", "verify":
		return history(j, op == "verify")
	case "relay":
		c, err := j.connect()
		if err != nil {
			return err
		}
		defer c.Close()
		ch, reqs, err := c.OpenChannel("session", nil)
		if err != nil {
			return err
		}
		defer ch.Close()
		go ssh.DiscardRequests(reqs)
		ok, err := ch.SendRequest("subsystem", true, ssh.Marshal(struct{ Subsystem string }{"sftp"}))
		if err != nil {
			return err
		}
		if !ok {
			return errors.New("SFTP subsystem refused")
		}
		go io.Copy(os.Stderr, ch.Stderr())
		go func() { io.Copy(ch, os.Stdin); ch.CloseWrite() }()
		_, err = io.Copy(os.Stdout, ch)
		return err
	case "stream", "plain", "probe":
		src := Tree{j.Src, nil}
		if j.Kind == "sftp" {
			if !remotePath(j.Src) {
				return errors.New("请使用 SFTP 绝对路径，如 /Users/me/Documents 或 /D:/Projects")
			}
			c, done, err := j.session()
			if err != nil {
				return err
			}
			defer done()
			src.remote = c
		}
		info, err := src.stat("")
		if err != nil {
			return err
		}
		if !info.IsDir() {
			return errors.New("请选择真实目录，不能选择链接或文件")
		}
		if op == "probe" {
			items, err := src.list("")
			if err == nil {
				fmt.Printf("认证成功，目录可读，共 %d 项", len(items))
			}
			return err
		}
		if op == "stream" {
			return archive(j, src, os.Stdout)
		}
		return plain(j, src, nil)
	}
	return errors.New("invalid command")
}
func push() error {
	var j Job
	var encrypted bool
	var pw, restic string
	f := flag.NewFlagSet("push", flag.ExitOnError)
	f.StringVar(&j.Host, "host", "", "接收端局域网 IPv4")
	f.IntVar(&j.Port, "port", 22, "SSH 端口")
	f.StringVar(&j.User, "user", "", "SSH 用户名")
	f.StringVar(&j.Identity, "key", "", "SSH 私钥文件")
	f.StringVar(&j.Fingerprint, "fingerprint", "", "接收端 Ed25519 SHA256:... 主机指纹")
	f.StringVar(&j.Src, "src", "", "本机源目录")
	f.StringVar(&j.Repo, "dest", "", "对端 SFTP 绝对路径")
	f.BoolVar(&encrypted, "encrypted", true, "使用 Restic 加密，明文请指定 -encrypted=false")
	f.StringVar(&pw, "password-file", "", "本机单独保存的 Restic 密码文件")
	f.StringVar(&restic, "restic", "restic", "本机 Restic 可执行文件")
	f.StringVar(&j.Excludes, "exclude", "", "明文模式可排除的文件名，逗号分隔")
	f.Parse(os.Args[2:])
	if !remotePath(j.Repo) || !filepath.IsAbs(j.Src) || filepath.Dir(j.Src) == j.Src || f.NArg() != 0 {
		return errors.New("请指定独立本地源目录和对端绝对路径，详见 push -h")
	}
	info, err := os.Lstat(j.Src)
	if err != nil {
		return err
	}
	if !info.IsDir() {
		return errors.New("源目录无效")
	}
	j.ID = "push"
	j.Kind = "push"
	for _, p := range []string{pw, j.Identity} {
		if p != "" {
			real, err := filepath.EvalSymlinks(p)
			if err != nil {
				return err
			}
			abs, err := filepath.Abs(real)
			if err != nil {
				return err
			}
			parent, err := filepath.EvalSymlinks(j.Src)
			if err != nil {
				return err
			}
			rel, err := filepath.Rel(parent, abs)
			if err == nil && filepath.IsLocal(rel) {
				return errors.New("SSH 私钥和备份密码不能放在源目录内")
			}
		}
	}
	if (encrypted && pw == "") || (!encrypted && pw != "") || (encrypted && j.Excludes != "") {
		return errors.New("加密需 -password-file，-exclude 只适用于明文模式")
	}
	c, done, err := j.session()
	if err != nil {
		return err
	}
	defer done()
	entries, err := c.ReadDir(j.Repo)
	if err != nil && !os.IsNotExist(err) {
		return err
	}
	hasRepo := false
	for _, e := range entries {
		if e.Name() == "config" {
			hasRepo = true
		}
	}
	if !encrypted {
		if hasRepo {
			return errors.New("不能写入加密仓库")
		}
		return plain(j, Tree{j.Src, nil}, c)
	}
	if !hasRepo && len(entries) > 0 {
		return errors.New("新加密仓库应为空")
	}
	if !hasRepo {
		if err = c.MkdirAll(j.Repo); err != nil {
			return err
		}
	}
	self, err := os.Executable()
	if err != nil {
		return err
	}
	pass, err := filepath.Abs(pw)
	if err != nil {
		return err
	}
	raw, err := os.ReadFile(pass)
	if err != nil || len(strings.TrimSpace(string(raw))) < 12 {
		return errors.New("请准备包含强随机密码的独立本地密码文件，至少 12 位")
	}
	relay := filepath.ToSlash(self)
	if strings.ContainsAny(relay, "'\"\n\r") {
		return errors.New("发送工具路径请避免引号和换行")
	}
	bin, err := exec.LookPath(restic)
	if err != nil {
		return err
	}
	bin, err = filepath.Abs(bin)
	if err != nil {
		return err
	}
	run := func(args ...string) error {
		opts := []string{"-r", "sftp:backup:" + j.Repo, "--password-file", pass, "-o", "sftp.command='" + relay + "' relay"}
		cmd := exec.Command(bin, append(opts, args...)...)
		cmd.Dir = j.Src
		j.Identity, _ = filepath.Abs(j.Identity)
		b, _ := json.Marshal(j)
		for _, v := range os.Environ() {
			if !strings.HasPrefix(strings.ToUpper(v), "RESTIC_") && !strings.HasPrefix(v, "BM_REQUEST=") {
				cmd.Env = append(cmd.Env, v)
			}
		}
		cmd.Env = append(cmd.Env, "BM_REQUEST="+string(b))
		cmd.Stdout = os.Stdout
		cmd.Stderr = os.Stderr
		return cmd.Run()
	}
	if !hasRepo {
		if err = run("init"); err != nil {
			return err
		}
	}
	return run("backup", "--iexclude", "备份恢复密钥", "--iexclude", "*.vhdx", "--iexclude", "*.vhd", ".")
}
func main() {
	var err error
	if len(os.Args) > 1 && os.Args[1] == "push" {
		err = push()
	} else if len(os.Args) == 2 && os.Getenv("BM_REQUEST") != "" {
		var j Job
		if err = json.Unmarshal([]byte(os.Getenv("BM_REQUEST")), &j); err == nil {
			err = request(os.Args[1], j)
		}
	} else {
		err = errors.New("请在终端使用 backup-transfer push -h 查看参数")
	}
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}
