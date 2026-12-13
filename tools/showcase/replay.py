"""Prepare isolated render harnesses for the two-fork comparison. Run at repo root.
python tools/showcase/replay.py <new-build-directory> original|studio
Build the prepared crate and run --demo --shot film.rgba --size 960x540 there.
"""
import csv
import hashlib
import io
from pathlib import Path
import shutil
import subprocess
import sys
import zipfile

if len(sys.argv) != 3 or sys.argv[2] not in ("original", "studio"):
    sys.exit("Usage: replay.py <new-build-directory> original|studio")
root = Path(sys.argv[1]).resolve()
if root.is_relative_to(Path.cwd()):
    sys.exit("Choose a new directory outside this checkout.")
studio = sys.argv[2] == "studio"
root.mkdir(parents=True)
if studio:
    for d in ["assets", "src"]:
        shutil.copytree(d, root / d, dirs_exist_ok=True)
    for f in ["Cargo.lock", "Cargo.toml", "app.manifest", "build.rs"]:
        shutil.copy2(f, root / f)
else:
    archive = subprocess.check_output(["git", "archive", "--format=zip", "d2e0908d538d6994d29203015434783214c0d679", "src",
                                       "assets", "Cargo.toml", "Cargo.lock", "app.manifest", "build.rs"])
    zipfile.ZipFile(io.BytesIO(archive)).extractall(root)

data = Path("docs/workload.csv").read_text(encoding="ascii").encode("ascii")
(root / "workload.csv").write_bytes(data)
print("Input SHA-256", hashlib.sha256(data).hexdigest())
rows = list(csv.DictReader(io.StringIO(data.decode("ascii"))))
assert len(rows) == 40 * 24
s = (root / "src/main.rs").read_text(encoding="utf8")
pos = s.index("    core.warm_up(cli.warm);",s.index("fn run_shot("))
s=s[:pos]+'''    if cli.opts.demo && out.ends_with(".rgba") {return core.comparison(out);}
'''+s[pos:]
(root / "src/main.rs").write_bytes(s.encode())
s=(root / "src/app.rs").read_text(encoding="utf8")
start=s.index("        if let Some(snap) = self.poll_source(dt) {",s.index("pub fn tick("))
end=s.index("\n        }",start)+10
s=s[:start]+s[end:]
s+=r'''
impl Core {
    pub fn comparison(&mut self, out:&str)->Result<(),String>{
        use std::io::Write;
        use crate::sys::{ProcEntry, Snapshot, procs, cc};
        let mut file=std::io::BufWriter::new(std::fs::File::create(out).unwrap());
        let mut audit=std::fs::File::create("audit.csv").unwrap();
        let mut events=std::fs::File::create("events.csv").unwrap();
        let mut rows=include_str!("../workload.csv").lines().skip(1);
        self.set_hour(Some(21.5));
        for second in 0..40usize {
            let mut entries=Vec::new();
            for _ in 0..24 {
                let line=rows.next().unwrap();
                let c:Vec<_>=line.split(',').collect();
                assert_eq!(c[0].parse::<usize>().unwrap(),second);
                let key=c[1];
                let conns:u32=c[5].parse().unwrap();
                let country=if conns>0 {cc(c[6])}else{0};
                let e=ProcEntry{
                    key:key.into(),name:format!("{}.exe",c[2]),detail:c[3].replace('_'," "),
                    category:procs::categorize(if c[2]=="obs" { "obs64" } else { c[2] }),school:c[7]=="1",
                    mem_mb:c[4].parse().unwrap(),cpu:c[8].parse().unwrap(),
                    procs:1,pid:c[9].parse().unwrap(),conns,
                    countries:if conns>0 {vec![(country,conns)]}else{vec![]},
                    fresh:if c[10]=="1"{vec![country]}else{vec![]},
                };
                entries.push(e);
            }
            let snap=Snapshot{cpu_total:entries.iter().map(|e|e.cpu).sum(),
                mem_used_gb:entries.iter().map(|e|e.mem_mb).sum::<f32>()/1024.,
                mem_total_gb:16.,proc_count:entries.len() as u32,
                conn_count:entries.iter().map(|e|e.conns).sum(),entries};
            writeln!(audit,"{second},{snap:?}").unwrap();
            // STUDIO
            self.apply(snap);
            if second==0 {for _ in 0..240 {self.tick(1./24.);}}
            for f in 0..24 {
                self.tick(1./24.);
                let (w,h,rgba)=self.shot();
                assert_eq!((w,h),(960,540));
                file.write_all(&rgba).unwrap();
                // EVENTS
            }
            if second%10==9{eprintln!("{} s",second+1);}
        }
        assert!(rows.next().is_none());
        file.flush().unwrap();
        Ok(())
    }
}
'''
s=s.replace('writeln!(audit,"{second},{snap:?}").unwrap();','''writeln!(audit,"{second},{:?},{:?},{},{}",snap.cpu_total,snap.mem_used_gb,snap.proc_count,snap.conn_count).unwrap();
            for e in &snap.entries {writeln!(audit,"{}|{}|{}|{:?}|{}|{}|{}|{}|{}|{}|{:?}|{:?}",e.key,e.name,e.detail,e.category,e.school,e.mem_mb,e.cpu,e.procs,e.pid,e.conns,e.countries,e.fresh).unwrap();}''')
if studio:
    s=s.replace('// STUDIO','''use crate::scene::Reef::*;
            self.studio.reef=[Moonveil,Ember,Pacific,Abyss][second/10];
            self.studio.life=true;self.studio.garden=true;self.studio.glow=true;
            self.hud.dock.tune.0[crate::tune::DENSITY]=100;
            self.hud.dock.tune.0[crate::tune::GLOW]=175;
            self.hud.dock.tune.0[crate::tune::BLOOM]=145;''').replace('// EVENTS','''for fish in &self.world.fish {
                    if ["code","moonveil:resident","discord"].contains(&fish.info.key.as_str()){
                        let pos=self.screen_pos_of(&fish.info.key).unwrap_or((-1.,-1.));
                        writeln!(events,"{},{},{:?},{:.3},{:.1},{:.1}",second*24+f,fish.info.key,fish.species,fish.len,pos.0,pos.1).unwrap();
                    }
                }''')
(root / "src/app.rs").write_bytes(s.encode())
