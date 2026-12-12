// Build-time only: streams the GeoNames dump into a compact, indexed SQLite file.
using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.IO.Compression;
using System.Runtime.InteropServices;
using System.Text;
using System.Xml;

public static class BuildCities {
    const string Lib = "winsqlite3.dll";
    [DllImport(Lib, CallingConvention=CallingConvention.Cdecl)] static extern int sqlite3_open_v2(byte[] path, out IntPtr db, int flags, IntPtr vfs);
    [DllImport(Lib, CallingConvention=CallingConvention.Cdecl)] static extern int sqlite3_close(IntPtr db);
    [DllImport(Lib, CallingConvention=CallingConvention.Cdecl)] static extern int sqlite3_exec(IntPtr db, byte[] sql, IntPtr callback, IntPtr arg, IntPtr error);
    [DllImport(Lib, CallingConvention=CallingConvention.Cdecl)] static extern IntPtr sqlite3_errmsg(IntPtr db);
    [DllImport(Lib, CallingConvention=CallingConvention.Cdecl)] static extern int sqlite3_prepare_v2(IntPtr db, byte[] sql, int count, out IntPtr st, IntPtr tail);
    [DllImport(Lib, CallingConvention=CallingConvention.Cdecl)] static extern int sqlite3_finalize(IntPtr st);
    [DllImport(Lib, CallingConvention=CallingConvention.Cdecl)] static extern int sqlite3_reset(IntPtr st);
    [DllImport(Lib, CallingConvention=CallingConvention.Cdecl)] static extern int sqlite3_bind_text(IntPtr st, int i, byte[] text, int len, IntPtr destructor);
    [DllImport(Lib, CallingConvention=CallingConvention.Cdecl)] static extern int sqlite3_bind_int64(IntPtr st, int i, long val);
    [DllImport(Lib, CallingConvention=CallingConvention.Cdecl)] static extern int sqlite3_bind_double(IntPtr st, int i, double val);
    [DllImport(Lib, CallingConvention=CallingConvention.Cdecl)] static extern int sqlite3_step(IntPtr st);
    static byte[] Utf8(string s) { return Encoding.UTF8.GetBytes(s+"\0"); }
    static void Check(IntPtr db,int rc) { if(rc!=0) throw new Exception("SQLite error "+rc+": "+(db==IntPtr.Zero?"open failed":Marshal.PtrToStringAnsi(sqlite3_errmsg(db)))); }
    static void Exec(IntPtr db,string sql) { Check(db,sqlite3_exec(db,Utf8(sql),IntPtr.Zero,IntPtr.Zero,IntPtr.Zero)); }
    static void Text(IntPtr db,IntPtr st,int i,string text) { Check(db,sqlite3_bind_text(st,i,Utf8(text),-1,new IntPtr(-1))); }
    static string Lookup(Dictionary<string,string> map,string key,string fallback) { string v; return map.TryGetValue(key,out v)?v:fallback; }
    static Dictionary<string,string> Zones(string xml,string backward) {
        var z=new Dictionary<string,string>(StringComparer.Ordinal);
        var settings=new XmlReaderSettings { DtdProcessing=DtdProcessing.Ignore, XmlResolver=null };
        using(var reader=XmlReader.Create(xml,settings)) while(reader.Read()) if(reader.NodeType==XmlNodeType.Element && reader.Name=="mapZone") {
            string key=reader.GetAttribute("other");
            foreach(string id in reader.GetAttribute("type").Split(new[]{' '},StringSplitOptions.RemoveEmptyEntries)) z[id]=key;
        }
        // IANA backward aliases can appear in either source; resolve both directions.
        var links=new List<string[]>();
        foreach(string line in File.ReadLines(backward)) { string[] a=line.Split((char[])null,StringSplitOptions.RemoveEmptyEntries); if(a.Length>=3 && a[0]=="Link") links.Add(a); }
        bool changed; do { changed=false; foreach(var a in links) { string v; if(z.TryGetValue(a[1],out v) && !z.ContainsKey(a[2])) { z[a[2]]=v; changed=true; } else if(z.TryGetValue(a[2],out v) && !z.ContainsKey(a[1])) { z[a[1]]=v; changed=true; } } } while(changed);
        return z;
    }
    public static void Run(string archive,string xml,string backward,string countries,string regions,string output) {
        var z=Zones(xml,backward);var country=new Dictionary<string,string>();var region=new Dictionary<string,string>();
        foreach(string line in File.ReadLines(countries)) { if(line.StartsWith("#")) continue;var p=line.Split('\t');if(p.Length>4)country[p[0]]=p[4]; }
        foreach(string line in File.ReadLines(regions)) { var p=line.Split('\t');if(p.Length>1)region[p[0]]=p[1]; }
        IntPtr db=IntPtr.Zero,st=IntPtr.Zero;long count=0,unmapped=0;var culture=CultureInfo.InvariantCulture;
        try {
            Check(db,sqlite3_open_v2(Utf8(output),out db,6,IntPtr.Zero));
            Exec(db,"PRAGMA journal_mode=OFF; PRAGMA synchronous=OFF; PRAGMA temp_store=FILE; PRAGMA cache_size=-32768; CREATE TABLE places(id INTEGER PRIMARY KEY,name TEXT NOT NULL,ascii TEXT NOT NULL,country TEXT NOT NULL,region TEXT NOT NULL,zone TEXT NOT NULL,lon REAL NOT NULL,lat REAL NOT NULL,pop INTEGER NOT NULL,cc TEXT NOT NULL,namekey TEXT NOT NULL,asciikey TEXT NOT NULL,countrykey TEXT NOT NULL,regionkey TEXT NOT NULL); BEGIN;");
            Check(db,sqlite3_prepare_v2(db,Utf8("INSERT INTO places VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?)"),-1,out st,IntPtr.Zero));
            using(var zip=ZipFile.OpenRead(archive)) {
                var entry=zip.GetEntry("allCountries.txt");if(entry==null)throw new InvalidDataException("allCountries.txt not found in GeoNames archive.");
                using(var reader=new StreamReader(entry.Open(),Encoding.UTF8)) {string line;while((line=reader.ReadLine())!=null) {
                    var p=line.Split('\t');if(p.Length<19||p[6]!="P"||p[7]=="PPLH"||p[7]=="PPLQ"||p[7]=="PPLW")continue;
                    long id,pop;double lat,lon;if(!long.TryParse(p[0],out id)||!double.TryParse(p[4],NumberStyles.Float,culture,out lat)||!double.TryParse(p[5],NumberStyles.Float,culture,out lon)||p[1].Length==0)continue;
                    long.TryParse(p[14],out pop);string cc=p[8],key=Lookup(z,p[17],""), countryName=Lookup(country,cc,cc), regionName=Lookup(region,cc+"."+p[10],"");if(key.Length==0)unmapped++;
                    Check(db,sqlite3_bind_int64(st,1,id));Text(db,st,2,p[1]);Text(db,st,3,p[2]);Text(db,st,4,countryName);Text(db,st,5,regionName);Text(db,st,6,key);Check(db,sqlite3_bind_double(st,7,lon));Check(db,sqlite3_bind_double(st,8,lat));Check(db,sqlite3_bind_int64(st,9,pop));Text(db,st,10,cc);Text(db,st,11,p[1].ToLowerInvariant());Text(db,st,12,p[2].ToLowerInvariant());Text(db,st,13,countryName.ToLowerInvariant());Text(db,st,14,regionName.ToLowerInvariant());
                    int rc=sqlite3_step(st);if(rc!=101)Check(db,rc);Check(db,sqlite3_reset(st));count++;if(count%250000==0)Console.WriteLine("Imported {0:N0} populated places...",count);
                }}
            }
            if(count<1000000)throw new InvalidDataException("Expected the full GeoNames dump, but found fewer than one million populated places.");
            sqlite3_finalize(st);st=IntPtr.Zero;
            Console.WriteLine("Building search indexes...");
            Exec(db,"COMMIT; CREATE INDEX places_name ON places(namekey); CREATE INDEX places_ascii ON places(asciikey); PRAGMA user_version=1;");
            Console.WriteLine("City database: {0:N0} places; {1:N0} without a mapped Windows time zone.",count,unmapped);
        } finally { if(st!=IntPtr.Zero)sqlite3_finalize(st);if(db!=IntPtr.Zero)sqlite3_close(db); }
    }
}
