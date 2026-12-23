$:.unshift '/liquid/lib'; require 'strscan'; require 'json'; require 'yaml'
class StringScanner; def peek_byte = string.getbyte(pos); def scan_byte; b=string.getbyte(pos); self.pos+=1 if b; b; end; end
require 'liquid'
class Obj < Liquid::Drop
  def initialize(n,h,known); @n=n;@h=h;@k=known; end
  def liquid_method_missing(k); return @h[k] if @h.key?(k); return nil if @k.nil?||@k.include?(k); raise Liquid::UndefinedDropMethod,"#{@n} has no property \"#{k}\""; end
  def to_s = "#{@n}Drop"
end
OBJ=JSON.parse(File.read('/docs/data/objects.json')).to_h{|o|[o['name'],(o['properties']||[]).to_h{|p|[p['name'],p['return_type']&.first]}]}
def wrap(type,v)
  case v
  when Array then v.map{|x|wrap(type,x)}
  when Hash then v=v.dup; type=v.delete('$type')||type; pr=OBJ[type]; pr&.any? ? Obj.new(type,v.to_h{|k,x| raise "fixture: #{type} has no #{k}" unless pr.key?(k); rt=pr[k]; [k,wrap(rt && (rt['type']=='array' ? rt['array_value'] : rt['type']),x)]},pr.keys) : v.transform_values{|x|wrap(nil,x)}
  else v end
end
class Skip < Liquid::Block; def parse(t); while (x=t.shift); break if x=~/\A\{%-?\s*end#{@tag_name}\b/; end; end; def render_to_output_buffer(_c,o)=o; end
%w[doc schema stylesheet javascript].each{|n| Liquid::Environment.default.register_tag(n,Skip)}
class TFS; def initialize(r)=@r=r; def read_template_file(n)=File.read("#{@r}/snippets/#{n}.liquid"); end
module F
  def t(k,a={}) = (v=@context.registers[:loc].dig(*k.split('.')); raise Liquid::ArgumentError,"missing translation #{k}" if v.nil?; v=v[a['count'].to_i==1?'one':'other'] if v.is_a?(Hash); v.gsub(/\{\{\s*(\w+)\s*\}\}/){a.fetch($1){raise Liquid::ArgumentError,"translation #{k} needs #{$1}"}.to_s})
  def handleize(s)=s.to_s.downcase.gsub(/[^a-z0-9]+/,'-').gsub(/^-|-$/,'')
  def json(x)=JSON.generate(x)
  def money(c)=format('$%.2f',c.to_i/100.0)
end
Liquid::Environment.default.register_filter(F)
def loc(root,f)=JSON.parse(File.read("#{root}/locales/#{f}").sub(/\A\s*\/\*.*?\*\//m,'').gsub(/^\s*\/\/.*$/,'').gsub(/,(\s*[}\]])/,'\1'))
def rend(root,name,json,locf='en.default.json')
  data=JSON.parse(json); src=File.read("#{root}/snippets/#{name}.liquid")
  params=src.scan(/@param\s+(?:\{([^}]*)\})?\s*\[?(\w+)\]?/).to_h{|t,n|[n,t]}
  env=params.keys.to_h{|k|[k,nil]}.merge(data.to_h{|k,v| ty=params[k]&.sub('[]',''); ty=k if ty.nil?||ty=='object'; [k,wrap(ty,v)]})
  t=Liquid::Template.parse(src,error_mode: :strict2,line_numbers:true)
  o=t.render(Liquid::Context.build(static_environments:env,registers:Liquid::Registers.new(file_system:TFS.new(root),loc:loc(root,locf))).tap{|c|c.strict_variables=true;c.strict_filters=true})
  JSON.generate(out:o,errors:t.errors.map(&:message).uniq)
end
# Strictness of our own: Shopify's strict_variables ignores static environments and is dropped inside {% render %}.
module Strict
  def find_variable(key, raise_on_not_found: true)
    if raise_on_not_found && key!='self' && !known?(key)
      dp=(registers[:doc]||{})[@template_name.to_s]||[]
      raise Liquid::UndefinedVariable,"undefined variable #{key}" unless dp.include?(key)
    end
    super(key, raise_on_not_found: false)
  end
  def known?(k)=(@scopes+@environments+@static_environments).any?{|s|s.key?(k)}
  def new_isolated_subcontext = super.tap{|c| c.strict_filters=strict_filters}
end
Liquid::Context.prepend(Strict)
def docparams(root)=Dir["#{root}/snippets/*.liquid"].to_h{|f|[File.basename(f,'.liquid'),(x=File.read(f)).scan(/@param\s+(?:\{[^}]*\}\s*)?\[?(\w+)\]?/).flatten+assigned(x)]}
def assigned(src)=src.scan(/(?:assign|capture)\s+(\w+)/).flatten
def rend(root,name,json,locf='en.default.json')
  data=JSON.parse(json); src=File.read("#{root}/snippets/#{name}.liquid"); @docs||={}; d=(@docs[root]||=docparams(root))
  t=Liquid::Template.parse(src,error_mode: :strict2,line_numbers:true); t.name=name
  c=Liquid::Context.build(static_environments:data.to_h{|k,v|[k,wrap(k,v)]},registers:Liquid::Registers.new(file_system:TFS.new(root),loc:loc(root,locf),doc:d))
  c.template_name=name; c.strict_filters=true; o=t.render(c); JSON.generate(out:o,errors:t.errors.map{|e|"#{e.template_name}: #{e.message}"}.uniq)
end
