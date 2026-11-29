package com.nitrome.engine_specific
{
   import com.nitrome.engine.Clip;
   import com.nitrome.engine.Rect;
   import flash.display.Sprite;
   
   public class BlockClip extends Clip
   {
      
      public var b:Block;
      
      public var spawn:Boolean = false;
      
      public function BlockClip(param1:Sprite, param2:Game)
      {
         super(param1,param2);
         block = true;
      }
      
      public function debug() : void
      {
         this.b.draw(g.debug);
         if(this.b.stacked > 0)
         {
            if(this.b.stacked & Rect.UP)
            {
               g.debug.moveTo(this.b.x + this.b.width * 0.5,this.b.y + this.b.height * 0.5);
               g.debug.lineTo(this.b.x + this.b.width * 0.5,this.b.y);
            }
            if(this.b.stacked & Rect.RIGHT)
            {
               g.debug.moveTo(this.b.x + this.b.width * 0.5,this.b.y + this.b.height * 0.5);
               g.debug.lineTo(this.b.x + this.b.width,this.b.y + this.b.height * 0.5);
            }
            if(this.b.stacked & Rect.DOWN)
            {
               g.debug.moveTo(this.b.x + this.b.width * 0.5,this.b.y + this.b.height * 0.5);
               g.debug.lineTo(this.b.x + this.b.width * 0.5,this.b.y + this.b.height);
            }
            if(this.b.stacked & Rect.LEFT)
            {
               g.debug.moveTo(this.b.x + this.b.width * 0.5,this.b.y + this.b.height * 0.5);
               g.debug.lineTo(this.b.x,this.b.y + this.b.height * 0.5);
            }
         }
      }
   }
}

