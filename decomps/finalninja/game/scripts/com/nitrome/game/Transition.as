package com.nitrome.game
{
   import com.nitrome.engine.Dot;
   import com.nitrome.engine.Line;
   import flash.display.Bitmap;
   import flash.display.BitmapData;
   import flash.display.MovieClip;
   import flash.display.Shape;
   import flash.events.Event;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol103")]
   public class Transition extends MovieClip
   {
      
      public static const TWEEN_DELAY:int = 15;
      
      public static const SLASH:int = 1;
      
      public static const FADE:int = 2;
      
      public static const SLIDE:int = 4;
      
      public var mask_right:Shape;
      
      public var bitmap_right:Bitmap;
      
      public var count:int;
      
      public var state:int;
      
      public var step:Number;
      
      public var tweening:Boolean;
      
      public var bitmapdata:BitmapData;
      
      public var bitmap_left:Bitmap;
      
      public var next_frame:String;
      
      public var line:Line;
      
      public var mask_left:Shape;
      
      public var slash:Shape;
      
      public function Transition()
      {
         super();
         this.bitmapdata = new BitmapData(550,400,true,16777215);
         this.bitmap_left = new Bitmap(this.bitmapdata);
         this.bitmap_right = new Bitmap(this.bitmapdata);
         this.mask_left = new Shape();
         this.mask_right = new Shape();
         this.slash = new Shape();
         this.bitmap_left.visible = false;
         this.bitmap_right.visible = false;
         this.bitmap_left.mask = this.mask_left;
         this.bitmap_right.mask = this.mask_right;
         this.line = new Line(new Dot(275,0),new Dot(275,400));
         addChild(this.bitmap_left);
         addChild(this.bitmap_right);
         addChild(this.mask_left);
         addChild(this.mask_right);
         addChild(this.slash);
         this.count = 0;
         this.tweening = false;
         this.next_frame = "";
      }
      
      private function onEnterFrame(param1:Event) : void
      {
         if(this.state == SLASH)
         {
            this.state = FADE;
         }
         else if(this.state == FADE)
         {
            this.state = SLIDE;
         }
         else if(this.state == SLIDE)
         {
            this.slash.graphics.clear();
            ++this.count;
            if(this.line.b.x < this.line.a.x)
            {
               this.bitmap_left.x += this.line.dx * this.step;
               this.bitmap_left.y += this.line.dy * this.step;
               this.bitmap_right.x -= this.line.dx * this.step;
               this.bitmap_right.y -= this.line.dy * this.step;
            }
            else
            {
               this.bitmap_left.x -= this.line.dx * this.step;
               this.bitmap_left.y -= this.line.dy * this.step;
               this.bitmap_right.x += this.line.dx * this.step;
               this.bitmap_right.y += this.line.dy * this.step;
            }
            if(this.count >= TWEEN_DELAY)
            {
               this.bitmap_left.visible = false;
               this.bitmap_right.visible = false;
               removeEventListener(Event.ENTER_FRAME,this.onEnterFrame);
               this.tweening = false;
               if(this.next_frame != "")
               {
                  this.beginTransition(this.next_frame);
                  this.next_frame = "";
               }
            }
         }
      }
      
      public function doTween(param1:String, param2:int = 0) : void
      {
         if(!this.tweening)
         {
            this.beginTransition(param1);
         }
         else
         {
            this.next_frame = param1;
         }
      }
      
      public function beginTransition(param1:String) : void
      {
         this.tweening = true;
         var _loc2_:Number = -250 + Math.random() * 500;
         this.line.a.x = 275 + _loc2_;
         this.line.b.x = 275 - _loc2_;
         this.slash.graphics.clear();
         this.slash.graphics.lineStyle(5,0,0.05);
         this.slash.graphics.moveTo(this.line.a.x - 275,-200);
         this.slash.graphics.lineTo(this.line.b.x - 275,200);
         this.slash.graphics.lineStyle(2,0,0.05);
         this.slash.graphics.moveTo(this.line.a.x - 275,-200);
         this.slash.graphics.lineTo(this.line.b.x - 275,200);
         NitromeGame.timeline.curves_clip.visible = false;
         this.bitmapdata.draw(NitromeGame.timeline);
         NitromeGame.timeline.curves_clip.visible = true;
         this.slash.graphics.clear();
         this.line.updateLine();
         this.step = this.line.len / TWEEN_DELAY;
         this.mask_left.graphics.clear();
         this.mask_right.graphics.clear();
         this.mask_left.graphics.beginFill(16777215);
         this.mask_right.graphics.beginFill(16777215);
         this.mask_left.graphics.moveTo(0,0);
         this.mask_left.graphics.lineTo(this.line.a.x,0);
         this.mask_left.graphics.lineTo(this.line.b.x,400);
         this.mask_left.graphics.lineTo(0,400);
         this.mask_left.graphics.lineTo(0,0);
         this.mask_right.graphics.moveTo(this.line.a.x,0);
         this.mask_right.graphics.lineTo(550,0);
         this.mask_right.graphics.lineTo(550,400);
         this.mask_right.graphics.lineTo(this.line.b.x,400);
         this.mask_right.graphics.lineTo(this.line.a.x,0);
         this.mask_left.graphics.endFill();
         this.mask_right.graphics.endFill();
         this.mask_left.x = this.mask_right.x = this.bitmap_left.x = this.bitmap_right.x = -275;
         this.mask_left.y = this.mask_right.y = this.bitmap_left.y = this.bitmap_right.y = -200;
         this.bitmap_left.visible = true;
         this.bitmap_right.visible = true;
         (parent as MovieClip).gotoAndStop(param1);
         this.count = 0;
         this.state = SLASH;
         addEventListener(Event.ENTER_FRAME,this.onEnterFrame,false,0,true);
      }
   }
}

