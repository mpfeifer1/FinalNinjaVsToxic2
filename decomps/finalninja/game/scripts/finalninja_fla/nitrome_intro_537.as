package finalninja_fla
{
   import adobe.utils.*;
   import flash.accessibility.*;
   import flash.desktop.*;
   import flash.display.*;
   import flash.errors.*;
   import flash.events.*;
   import flash.external.*;
   import flash.filters.*;
   import flash.geom.*;
   import flash.media.*;
   import flash.net.*;
   import flash.printing.*;
   import flash.profiler.*;
   import flash.sampler.*;
   import flash.system.*;
   import flash.text.*;
   import flash.text.engine.*;
   import flash.ui.*;
   import flash.utils.*;
   import flash.xml.*;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol2042")]
   public dynamic class nitrome_intro_537 extends MovieClip
   {
      
      public var clips:Array;
      
      public var _e:MovieClip;
      
      public var _m:MovieClip;
      
      public var _n:MovieClip;
      
      public var _o:MovieClip;
      
      public var _i:MovieClip;
      
      public var _r:MovieClip;
      
      public var _t:MovieClip;
      
      public var pos:Array;
      
      public var lines:MovieClip;
      
      public function nitrome_intro_537()
      {
         super();
         addFrameScript(0,this.frame1,153,this.frame154);
      }
      
      internal function frame1() : *
      {
         this.pos = [172,199,208,234,261,287,329];
         this.clips = new Array();
         this.clips[0] = "_n";
         this.clips[1] = "_i";
         this.clips[2] = "_t";
         this.clips[3] = "_r";
         this.clips[4] = "_o";
         this.clips[5] = "_m";
         this.clips[6] = "_e";
         addEventListener(Event.ENTER_FRAME,this.onEnterFrame,false,0,true);
      }
      
      internal function frame154() : *
      {
         removeEventListener(Event.ENTER_FRAME,this.onEnterFrame);
         NitromeGame.transition.doTween("pre_title_screen");
         stop();
      }
      
      public function onEnterFrame(param1:Event) : void
      {
         this.lines.graphics.clear();
         this.lines.graphics.lineStyle(2,0);
         var _loc2_:int = 0;
         while(_loc2_ < this.clips.length)
         {
            if(this[this.clips[_loc2_]] != null)
            {
               this.lines.graphics.moveTo(this.pos[_loc2_] + this[this.clips[_loc2_]].width * 0.5,-200);
               this.lines.graphics.lineTo(275 + this[this.clips[_loc2_]].x + this[this.clips[_loc2_]].width * 0.5,200 + this[this.clips[_loc2_]].y + this[this.clips[_loc2_]].height * 0.5);
            }
            _loc2_++;
         }
      }
   }
}

